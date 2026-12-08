use std::collections::{HashMap, HashSet};

use super::*;

type BrokenOverload = (usize, Code, String);

#[derive(Default)]
pub(super) struct Herencia {
    statics: HashMap<RoutineId, ClassId>,
    dynamic: HashSet<RoutineId>,
    open: HashSet<RoutineId>,
    overloads: HashMap<(ClassId, String), Vec<RoutineId>>,
    broken: HashMap<(ClassId, String), Vec<BrokenOverload>>,
    signatures: HashMap<RoutineId, String>,
}

pub(super) fn signature_of(params: &[ast::Param]) -> String {
    let mut parts = Vec::new();
    for param in params {
        let ty = match &param.ty {
            Some(ty) => format!("{ty:?}").to_ascii_lowercase(),
            None => "?".into(),
        };
        for _ in &param.names {
            parts.push(ty.clone());
        }
    }
    parts.join(";")
}

impl Lower<'_> {
    pub(super) fn static_owner(&self, routine: RoutineId) -> Option<ClassId> {
        self.herencia.statics.get(&routine).copied()
    }

    pub(super) fn is_static(&self, routine: RoutineId) -> bool {
        self.herencia.statics.contains_key(&routine)
    }

    pub(super) fn in_static(&self) -> bool {
        self.frame
            .as_ref()
            .and_then(|frame| frame.method)
            .is_some_and(|method| self.is_static(method))
    }

    pub(super) fn implicit_self(&self) -> R<(Expr, ClassId)> {
        if self.in_static()
            && let Some(class) = self.frame.as_ref().and_then(|frame| frame.class)
        {
            return Ok((Expr::Nil, class));
        }
        self.self_ref()
    }

    pub(super) fn instance_member(&self, object: &Expr, name: &str) -> R<()> {
        if matches!(object, Expr::Nil) && self.in_static() {
            return skip(
                Code::DelphiClass,
                format!("{name} es un miembro de instancia y no existe en un método de clase"),
            );
        }
        Ok(())
    }

    pub(super) fn register_overload(
        &mut self,
        class: ClassId,
        key: &str,
        id: RoutineId,
        params: &[ast::Param],
        open: bool,
    ) {
        if open {
            self.herencia.open.insert(id);
        }
        self.herencia
            .overloads
            .entry((class, key.to_string()))
            .or_default()
            .push(id);
        self.herencia.signatures.insert(id, signature_of(params));
    }

    pub(super) fn register_static(&mut self, class: ClassId, id: RoutineId, dynamic: bool) {
        self.herencia.statics.insert(id, class);
        if dynamic {
            self.herencia.dynamic.insert(id);
        }
    }

    fn fixed_dispatch(&self, routine: RoutineId, name: &str, by_class: bool) -> R<()> {
        if by_class || !self.herencia.dynamic.contains(&routine) {
            return Ok(());
        }
        skip(
            Code::DelphiClass,
            format!(
                "{name} es un método de clase virtual; solo se traduce llamado con el nombre de la clase"
            ),
        )
    }

    pub(super) fn register_broken_overload(
        &mut self,
        class: ClassId,
        key: &str,
        arity: usize,
        code: Code,
        reason: String,
    ) {
        self.herencia
            .broken
            .entry((class, key.to_string()))
            .or_default()
            .push((arity, code, reason));
    }

    pub(super) fn same_signature(&self, left: RoutineId, right: RoutineId) -> Option<bool> {
        let left = self.herencia.signatures.get(&left)?;
        let right = self.herencia.signatures.get(&right)?;
        Some(left == right)
    }

    pub(super) fn hidden_constructor(&self, class: ClassId, ctor: RoutineId) -> bool {
        let Some(owner) = self.program.method(ctor).map(|method| method.class) else {
            return false;
        };
        let display = self.program.routine(ctor).display.to_ascii_lowercase();
        let mut current = Some(class);
        while let Some(id) = current {
            if id == owner {
                return false;
            }
            let shadows = self.program.class(id).methods.iter().any(|routine| {
                self.program
                    .method(*routine)
                    .is_some_and(|method| method.kind == MethodKind::Constructor)
                    && self.program.routine(*routine).display.to_ascii_lowercase() == display
            });
            if shadows {
                return true;
            }
            current = self.program.class(id).base;
        }
        false
    }

    fn param_types(&self, routine: RoutineId) -> Vec<Type> {
        self.program
            .routine(routine)
            .params
            .iter()
            .map(|param| self.program.var(*param).ty.clone())
            .collect()
    }

    pub(super) fn candidates(&self, class: ClassId, key: &str) -> Vec<RoutineId> {
        let mut out: Vec<RoutineId> = Vec::new();
        let mut current = Some(class);
        while let Some(id) = current {
            if let Some(list) = self.herencia.overloads.get(&(id, key.to_string())) {
                let known = out.len();
                for routine in list {
                    let signature = self.herencia.signatures.get(routine);
                    if out[..known]
                        .iter()
                        .any(|seen| self.herencia.signatures.get(seen) == signature)
                    {
                        continue;
                    }
                    out.push(*routine);
                }
                if list
                    .iter()
                    .any(|routine| !self.herencia.open.contains(routine))
                {
                    break;
                }
            }
            current = self.program.class(id).base;
        }
        out
    }

    fn broken_with_arity(&self, class: ClassId, key: &str, arity: usize) -> Option<(Code, String)> {
        let mut current = Some(class);
        while let Some(id) = current {
            if let Some(list) = self.herencia.broken.get(&(id, key.to_string()))
                && let Some((_, code, reason)) = list.iter().find(|(count, ..)| *count == arity)
            {
                return Some((*code, reason.clone()));
            }
            current = self.program.class(id).base;
        }
        None
    }

    pub(super) fn override_target(
        &self,
        base: ClassId,
        key: &str,
        types: &[Type],
        signature: &str,
    ) -> Option<RoutineId> {
        let found: Vec<RoutineId> = self
            .candidates(base, key)
            .into_iter()
            .filter(|id| self.program.is_method(*id))
            .collect();
        if let Some(exact) = found
            .iter()
            .find(|id| self.herencia.signatures.get(*id).map(String::as_str) == Some(signature))
        {
            return Some(*exact);
        }
        let typed: Vec<RoutineId> = found
            .iter()
            .copied()
            .filter(|id| self.param_types(*id) == types)
            .collect();
        if let [exact] = typed.as_slice() {
            return Some(*exact);
        }
        match found.as_slice() {
            [single] => Some(*single),
            [] => match self.member(base, key) {
                Some((_, MemberSym::Method(id))) => Some(id),
                _ => None,
            },
            _ => None,
        }
    }

    pub(super) fn impl_target(
        &self,
        class: ClassId,
        routine: &ast::Routine,
    ) -> Option<Result<RoutineId, (Code, String)>> {
        let key = routine.name.to_ascii_lowercase();
        let list = self.herencia.overloads.get(&(class, key.clone()))?;
        let broken = self.herencia.broken.get(&(class, key)).map_or(0, Vec::len);
        if list.len() + broken < 2 {
            return None;
        }
        let wanted = signature_of(&routine.params);
        let found = list
            .iter()
            .find(|id| self.herencia.signatures.get(id) == Some(&wanted))
            .copied();
        Some(match found {
            Some(id) => Ok(id),
            None if broken > 0 => Err((
                Code::DelphiClass,
                format!(
                    "{}: esta sobrecarga no se pudo declarar y no se traduce",
                    routine.name
                ),
            )),
            None => Err((
                Code::DelphiClass,
                format!(
                    "{}: no se encontró la sobrecarga declarada con estos parámetros",
                    routine.name
                ),
            )),
        })
    }

    pub(super) fn pick_overload(
        &mut self,
        first: RoutineId,
        cands: Vec<RoutineId>,
        name: &str,
        args: &[ast::Expr],
        broken: Option<ClassId>,
    ) -> R<(RoutineId, Vec<Expr>)> {
        let key = name.to_ascii_lowercase();
        if let Some(class) = broken
            && let Some((code, reason)) = self.broken_with_arity(class, &key, args.len())
        {
            return skip(code, reason);
        }
        if cands.len() <= 1 {
            let target = cands.first().copied().unwrap_or(first);
            let arity = self.program.routine(target).params.len();
            let lowered = self.call_args(target, arity, args, name)?;
            return Ok((target, lowered));
        }
        let fitting: Vec<RoutineId> = cands
            .into_iter()
            .filter(|id| self.program.routine(*id).params.len() == args.len())
            .collect();
        match fitting.as_slice() {
            [] => {
                return skip(
                    Code::DelphiUnknown,
                    format!(
                        "ninguna sobrecarga de {name} recibe {} argumentos",
                        args.len()
                    ),
                );
            }
            [single] => {
                let arity = args.len();
                let lowered = self.call_args(*single, arity, args, name)?;
                return Ok((*single, lowered));
            }
            _ => {}
        }
        let mut values = Vec::new();
        for arg in args {
            values.push(self.expr(arg)?);
        }
        let mut best: Vec<(usize, RoutineId)> = Vec::new();
        for id in fitting {
            let types = self.param_types(id);
            let mut score = 0usize;
            let mut fits = true;
            for (value, ty) in values.iter().zip(&types) {
                let adapted = self.adapt(value.clone(), ty);
                if self.check_assignable(ty, &adapted).is_err() {
                    fits = false;
                    break;
                }
                score += if self.program.ty(value) == *ty { 2 } else { 1 };
            }
            if fits {
                best.push((score, id));
            }
        }
        let Some(top) = best.iter().map(|(score, _)| *score).max() else {
            return skip(
                Code::DelphiUnknown,
                format!("ninguna sobrecarga de {name} acepta estos argumentos"),
            );
        };
        let winners: Vec<RoutineId> = best
            .into_iter()
            .filter(|(score, _)| *score == top)
            .map(|(_, id)| id)
            .collect();
        let [chosen] = winners.as_slice() else {
            return skip(
                Code::DelphiUnknown,
                format!("la llamada a {name} es ambigua entre sus sobrecargas"),
            );
        };
        let types = self.param_types(*chosen);
        let lowered = values
            .into_iter()
            .zip(&types)
            .map(|(value, ty)| self.adapt(value, ty))
            .collect();
        Ok((*chosen, lowered))
    }

    pub(super) fn resolve_member_call(
        &mut self,
        class: ClassId,
        first: RoutineId,
        name: &str,
        args: &[ast::Expr],
    ) -> R<(RoutineId, Vec<Expr>)> {
        let key = name.to_ascii_lowercase();
        let cands = self.candidates(class, &key);
        self.pick_overload(first, cands, name, args, Some(class))
    }

    pub(super) fn static_expr(
        &mut self,
        object: Option<&Expr>,
        class: ClassId,
        id: RoutineId,
        name: &str,
        args: &[ast::Expr],
    ) -> R<Expr> {
        if let Some(object) = object {
            self.static_object(object)?;
        }
        let (routine, args) = self.resolve_member_call(class, id, name, args)?;
        self.same_kind(routine, true, name)?;
        self.fixed_dispatch(routine, name, object.is_none())?;
        if self.program.routine(routine).returns.is_none() {
            return skip(
                Code::DelphiUnknown,
                format!("{name} es un procedimiento y no devuelve valor"),
            );
        }
        Ok(Expr::Call(routine, args))
    }

    pub(super) fn static_stmt(
        &mut self,
        object: Option<&Expr>,
        class: ClassId,
        id: RoutineId,
        name: &str,
        args: &[ast::Expr],
        line: usize,
    ) -> R<Vec<Stmt>> {
        if let Some(object) = object {
            self.static_object(object)?;
        }
        let (routine, args) = self.resolve_member_call(class, id, name, args)?;
        self.same_kind(routine, true, name)?;
        self.fixed_dispatch(routine, name, object.is_none())?;
        self.done(Rule::DelphiRoutine, line);
        Ok(vec![Stmt::Call { routine, args }])
    }

    pub(super) fn same_kind(&self, routine: RoutineId, fixed: bool, name: &str) -> R<()> {
        if self.is_static(routine) == fixed {
            return Ok(());
        }
        skip(
            Code::DelphiClass,
            format!("{name} mezcla sobrecargas de clase y de instancia; no se traduce"),
        )
    }

    fn static_object(&self, object: &Expr) -> R<()> {
        let mut pure = true;
        object.walk(&mut |inner| {
            if matches!(
                inner,
                Expr::Call(..) | Expr::Method { .. } | Expr::New { .. } | Expr::Super { .. }
            ) {
                pure = false;
            }
        });
        if pure {
            Ok(())
        } else {
            skip(
                Code::DelphiClass,
                "Un método de clase llamado sobre una expresión con llamadas no se traduce",
            )
        }
    }

    pub(super) fn class_const(&mut self, class: ClassId, decl: &Decl) -> Result<(), EngineError> {
        let Decl::Const {
            name,
            ty,
            value,
            line,
            text,
        } = decl
        else {
            return Ok(());
        };
        let saved = self.frame.take();
        self.frame = Some(Frame {
            names: HashMap::new(),
            result: None,
            own: None,
            function: false,
            class: Some(class),
            method: None,
        });
        let declared = ty.as_ref().map(|ty| self.resolve_type(ty));
        let evaluated = match self.try_expr(value) {
            Ok(value) => Ok(value),
            Err(Fail::Skip(code, reason)) => Err((code, reason)),
            Err(Fail::Engine(error)) => {
                self.frame = saved;
                return Err(error);
            }
        };
        let lowered = match (&declared, evaluated) {
            (Some(Err((code, reason))), _) => Err((*code, reason.clone())),
            (_, Err(error)) => Err(error),
            (declared, Ok(value)) => {
                let ty = match declared {
                    Some(Ok(ty)) => ty.clone(),
                    _ => self.program.ty(&value),
                };
                Ok((self.adapt(value, &ty), ty))
            }
        };
        self.frame = saved;
        let key = name.to_ascii_lowercase();
        match lowered {
            Ok((value, ty)) => {
                let id = self.program.add_var(Var {
                    display: name.clone(),
                    ty,
                    kind: VarKind::Const,
                    init: Some(value),
                    line: *line,
                });
                self.program.globals.push(id);
                self.infos[class.0]
                    .members
                    .insert(key, MemberSym::Const(id));
                self.tracker.translated(Rule::DelphiVar, *line);
            }
            Err((code, reason)) => {
                self.tracker.untranslated(code, *line, reason.clone(), 1);
                self.note(code, text);
                self.infos[class.0]
                    .members
                    .insert(key, MemberSym::Broken(code, reason));
            }
        }
        Ok(())
    }

    pub(super) fn nested_members(
        &mut self,
        class: ClassId,
        decls: &[Decl],
    ) -> Result<(), EngineError> {
        for decl in decls {
            match decl {
                Decl::Const { .. } => self.class_const(class, decl)?,
                Decl::Type {
                    name, line, text, ..
                } => {
                    let reason = "los tipos anidados en una clase no se traducen".to_string();
                    self.tracker.untranslated(
                        Code::DelphiClass,
                        *line,
                        format!("{name}: {reason}"),
                        1,
                    );
                    self.note(Code::DelphiClass, text);
                    self.infos[class.0].members.insert(
                        name.to_ascii_lowercase(),
                        MemberSym::Broken(Code::DelphiClass, reason),
                    );
                }
                Decl::Var { .. } => {}
            }
        }
        Ok(())
    }

    pub(super) fn class_var(&mut self, class: ClassId, field: &ast::FieldDecl) {
        let reason = "las variables de clase (class var) no se traducen".to_string();
        self.tracker.untranslated(
            Code::DelphiClass,
            field.line,
            format!("{}: {reason}", field.names.join(", ")),
            field.names.len() as u64,
        );
        self.note(Code::DelphiClass, &field.text);
        for name in &field.names {
            self.infos[class.0].members.insert(
                name.to_ascii_lowercase(),
                MemberSym::Broken(Code::DelphiClass, reason.clone()),
            );
        }
    }

    pub(super) fn inherited_member(&mut self, name: &str) -> R<Option<(ClassId, MemberSym)>> {
        let Some(class) = self.frame.as_ref().and_then(|frame| frame.class) else {
            return skip(
                Code::DelphiClass,
                "inherited solo tiene sentido dentro de un método",
            );
        };
        let Some(base) = self.program.class(class).base else {
            return Ok(None);
        };
        Ok(self.member(base, &name.to_ascii_lowercase()))
    }

    pub(super) fn inherited_read(&mut self, name: &str) -> R<Option<Expr>> {
        let Some((_, member)) = self.inherited_member(name)? else {
            return Ok(None);
        };
        let read = match member {
            MemberSym::Field(id) => Access::Field(id),
            MemberSym::Const(id) => return Ok(Some(Expr::Var(id))),
            MemberSym::Prop(prop) => match prop.read {
                Some(access) => access,
                None => {
                    return skip(
                        Code::DelphiClass,
                        format!("La propiedad {name} es de solo escritura"),
                    );
                }
            },
            MemberSym::Broken(code, reason) => return skip(code, reason),
            MemberSym::Method(_) | MemberSym::Static(_) => return Ok(None),
        };
        let (object, _) = self.self_ref()?;
        Ok(Some(match read {
            Access::Field(id) => Expr::Field(Box::new(object), id),
            Access::Method(routine) => Expr::Method {
                object: Box::new(object),
                routine,
                args: Vec::new(),
            },
        }))
    }

    pub(super) fn inherited_assign(
        &mut self,
        target: &ast::Expr,
        lowered: Option<&Expr>,
        source: Option<&ast::Expr>,
        line: usize,
    ) -> R<Vec<Stmt>> {
        let ast::Expr::Name(name) = target else {
            return skip(
                Code::DelphiClass,
                "inherited sobre una propiedad indexada no se traduce",
            );
        };
        let Some((_, member)) = self.inherited_member(name)? else {
            return skip(
                Code::DelphiClass,
                match self.frame_foreign() {
                    Some(parent) => {
                        format!("inherited {name} viene de {parent}, que no se traduce")
                    }
                    None => format!("inherited: la clase base no define {name}"),
                },
            );
        };
        let access = match member {
            MemberSym::Field(id) => Access::Field(id),
            MemberSym::Prop(prop) => match prop.write {
                Some(access) => access,
                None => {
                    return skip(
                        Code::DelphiClass,
                        format!("La propiedad {name} es de solo lectura"),
                    );
                }
            },
            MemberSym::Broken(code, reason) => return skip(code, reason),
            _ => {
                return skip(
                    Code::DelphiClass,
                    format!("{name} no es un campo ni una propiedad y no se asigna"),
                );
            }
        };
        let (object, _) = self.self_ref()?;
        let ty = match &access {
            Access::Field(id) => self.program.var(*id).ty.clone(),
            Access::Method(id) => {
                let param = self.program.routine(*id).params[0];
                self.program.var(param).ty.clone()
            }
        };
        let value = match (lowered, source) {
            (Some(value), _) => value.clone(),
            (None, Some(source)) => self.expr(source)?,
            _ => return skip(Code::DelphiClass, "inherited sin valor que asignar"),
        };
        let value = self.adapt(value, &ty);
        self.check_assignable(&ty, &value)?;
        self.done(Rule::DelphiAssign, line);
        Ok(match access {
            Access::Field(field) => vec![Stmt::SetField {
                object,
                field,
                value,
                round: Round::HalfUp,
            }],
            Access::Method(routine) => vec![Stmt::CallMethod {
                object,
                routine,
                args: vec![value],
            }],
        })
    }
}
