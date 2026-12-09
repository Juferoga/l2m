use std::collections::{HashMap, HashSet};

use super::*;

const IMPLICIT_INTERFACES: &[&str] = &["iinterface", "iunknown", "iinvokable"];

fn visibility(vis: Vis) -> Visibility {
    match vis {
        Vis::Private => Visibility::Private,
        Vis::Protected => Visibility::Protected,
        Vis::Public => Visibility::Public,
    }
}

impl Lower<'_> {
    pub(super) fn register_classes(&mut self, decls: &[Decl]) {
        let mut done = vec![false; decls.len()];
        loop {
            let mut progress = false;
            for (index, decl) in decls.iter().enumerate() {
                match decl {
                    Decl::Type {
                        name,
                        def: TypeDef::Class(def),
                        line,
                        ..
                    } if !done[index] => {
                        if let Ok(base) = self.class_base(def) {
                            self.add_class(name, def, *line, base, None, None);
                            done[index] = true;
                            progress = true;
                        }
                    }
                    Decl::Type {
                        name,
                        def: TypeDef::Alias(TypeRef::Named(target)),
                        ..
                    } => {
                        if let Some(&id) = self.class_keys.get(&target.to_ascii_lowercase()) {
                            let key = name.to_ascii_lowercase();
                            self.class_keys.insert(key.clone(), id);
                            self.types.insert(key, Ok(Type::Object(id)));
                        }
                    }
                    _ => {}
                }
            }
            if progress {
                continue;
            }
            let pending: Vec<(usize, &String, &ast::ClassDef, usize)> = decls
                .iter()
                .enumerate()
                .filter_map(|(index, decl)| match decl {
                    Decl::Type {
                        name,
                        def: TypeDef::Class(def),
                        line,
                        ..
                    } if !done[index] && !def.interface => Some((index, name, def, *line)),
                    _ => None,
                })
                .collect();
            let waiting: HashSet<String> = pending
                .iter()
                .map(|(_, name, ..)| name.to_ascii_lowercase())
                .collect();
            let depends = |def: &ast::ClassDef| {
                def.base
                    .iter()
                    .chain(def.interfaces.iter())
                    .any(|parent| waiting.contains(&parent.to_ascii_lowercase()))
            };
            let pick = pending
                .iter()
                .find(|(_, _, def, _)| !depends(def))
                .or_else(|| pending.first());
            let Some(&(index, name, def, line)) = pick else {
                break;
            };
            let (base, foreign, parent) = self.partial_base(def);
            self.add_class(name, def, line, base, Some(foreign), parent);
            done[index] = true;
        }
    }

    fn add_class(
        &mut self,
        name: &str,
        def: &ast::ClassDef,
        line: usize,
        base: Option<ClassId>,
        foreign: Option<String>,
        foreign_class: Option<String>,
    ) {
        let key = name.to_ascii_lowercase();
        let id = ClassId(self.program.classes.len());
        self.program.classes.push(Class {
            display: name.to_string(),
            base,
            interface: def.interface,
            record: def.record,
            exception: false,
            fields: Vec::new(),
            field_visibility: Vec::new(),
            methods: Vec::new(),
            line,
        });
        self.infos.push(ClassInfo {
            members: HashMap::new(),
            foreign,
            foreign_class,
            ready: false,
        });
        self.class_keys.insert(key.clone(), id);
        self.types.insert(key, Ok(Type::Object(id)));
    }

    fn is_interface(&self, name: &str) -> Option<ClassId> {
        self.class_keys
            .get(&name.to_ascii_lowercase())
            .copied()
            .filter(|id| self.program.class(*id).interface)
    }

    pub(super) fn class_base(&self, def: &ast::ClassDef) -> Result<Option<ClassId>, String> {
        let mut base = def.base.clone();
        let mut interfaces = def.interfaces.clone();
        if !def.interface
            && let Some(first) = &base
            && (self.is_interface(first).is_some()
                || IMPLICIT_INTERFACES.contains(&first.to_ascii_lowercase().as_str()))
        {
            interfaces.insert(0, first.clone());
            base = None;
        }
        interfaces
            .retain(|name| !IMPLICIT_INTERFACES.contains(&name.to_ascii_lowercase().as_str()));
        let base = match base {
            None => None,
            Some(base) => {
                let key = base.to_ascii_lowercase();
                let implicit = if def.interface {
                    IMPLICIT_INTERFACES.contains(&key.as_str())
                } else {
                    matches!(key.as_str(), "tobject" | "tinterfacedobject")
                };
                if implicit {
                    None
                } else {
                    match self.class_keys.get(&key) {
                        Some(id) if self.program.class(*id).interface == def.interface => Some(*id),
                        _ if def.interface => {
                            return Err(format!(
                                "hereda de la interfaz {base}, que no está en el programa"
                            ));
                        }
                        _ => {
                            return Err(format!(
                                "hereda de {base}, que no es una clase traducible"
                            ));
                        }
                    }
                }
            }
        };
        match interfaces.as_slice() {
            [] => Ok(base),
            [single] if base.is_none() => match self.is_interface(single) {
                Some(id) => Ok(Some(id)),
                None => Err(format!("implementa {single}, que no es una interfaz del programa")),
            },
            _ => Err("implementa varias interfaces o hereda de una clase e implementa interfaces, que no se traducen".into()),
        }
    }

    fn partial_base(&self, def: &ast::ClassDef) -> (Option<ClassId>, String, Option<String>) {
        let mut dropped: Vec<String> = def
            .interfaces
            .iter()
            .filter(|name| !IMPLICIT_INTERFACES.contains(&name.to_ascii_lowercase().as_str()))
            .cloned()
            .collect();
        let mut base = None;
        let mut parent = None;
        if let Some(first) = &def.base {
            let key = first.to_ascii_lowercase();
            let implicit = IMPLICIT_INTERFACES.contains(&key.as_str())
                || matches!(key.as_str(), "tobject" | "tinterfacedobject");
            match self.class_keys.get(&key) {
                _ if implicit => {}
                Some(id) if !self.program.class(*id).interface => base = Some(*id),
                Some(_) => dropped.insert(0, first.clone()),
                None => {
                    dropped.insert(0, first.clone());
                    let mut chars = first.chars();
                    let interface_like = chars.next() == Some('I')
                        && chars.next().is_some_and(|next| next.is_ascii_uppercase());
                    if !interface_like {
                        parent = Some(first.clone());
                    }
                }
            }
        }
        (base, dropped.join(", "), parent)
    }

    fn foreign_class(&self, class: ClassId) -> Option<String> {
        let mut current = Some(class);
        while let Some(id) = current {
            if let Some(parent) = &self.infos[id.0].foreign_class {
                return Some(parent.clone());
            }
            current = self.program.class(id).base;
        }
        None
    }

    pub(super) fn frame_foreign(&self) -> Option<String> {
        let class = self.frame.as_ref()?.class?;
        self.foreign_class(class)
    }

    pub(super) fn undeclared(&self, code: Code, message: String, name: &str) -> Fail {
        match self.frame_foreign() {
            Some(foreign) => Fail::Skip(
                Code::DelphiClass,
                format!(
                    "{name} no está declarado; puede ser un miembro heredado de {foreign}, que no se traduce"
                ),
            ),
            None => Fail::Skip(code, message),
        }
    }

    fn not_member(&self, class: ClassId, name: &str) -> Fail {
        let display = &self.program.class(class).display;
        Fail::Skip(
            Code::DelphiClass,
            match self.foreign_class(class) {
                Some(foreign) => format!(
                    "{name} no es un miembro de {display}; puede venir de {foreign}, que no se traduce"
                ),
                None => format!("{name} no es un miembro de {display}"),
            },
        )
    }

    pub(super) fn member(&self, class: ClassId, key: &str) -> Option<(ClassId, MemberSym)> {
        let mut current = Some(class);
        while let Some(id) = current {
            if let Some(member) = self.infos[id.0].members.get(key) {
                return Some((id, member.clone()));
            }
            current = self.program.class(id).base;
        }
        None
    }

    fn find_method(&self, class: ClassId, key: &str) -> Option<RoutineId> {
        match self.member(class, key) {
            Some((_, MemberSym::Method(id))) => Some(id),
            _ => None,
        }
    }

    pub(super) fn chain_destructor(&self, class: Option<ClassId>) -> Option<RoutineId> {
        let mut current = class;
        while let Some(id) = current {
            for routine in &self.program.class(id).methods {
                if self
                    .program
                    .method(*routine)
                    .is_some_and(|method| method.kind == MethodKind::Destructor)
                {
                    return Some(*routine);
                }
            }
            current = self.program.class(id).base;
        }
        None
    }

    fn broken_member(
        &mut self,
        class: ClassId,
        name: &str,
        code: Code,
        reason: String,
        line: usize,
    ) {
        self.tracker.warn(code, line, format!("{name}: {reason}"));
        self.infos[class.0]
            .members
            .insert(name.to_ascii_lowercase(), MemberSym::Broken(code, reason));
    }

    pub(super) fn flush_classes(
        &mut self,
        waiting: &mut Vec<(ClassId, &ast::ClassDef, usize)>,
        force: bool,
    ) -> Result<(), EngineError> {
        loop {
            let next = waiting.iter().position(|(id, ..)| {
                force
                    || self
                        .program
                        .class(*id)
                        .base
                        .is_none_or(|base| self.infos[base.0].ready)
            });
            let Some(index) = next else {
                return Ok(());
            };
            let (id, def, line) = waiting.remove(index);
            if let Some(foreign) = self.infos[id.0].foreign.clone() {
                let name = self.program.class(id).display.clone();
                self.tracker.warn(
                    Code::DelphiClass,
                    line,
                    format!(
                        "La clase {name} se tradujo sin heredar de {foreign}; lo que use de ahí queda como TODO"
                    ),
                );
            }
            self.class_members(id, def, line)?;
            self.infos[id.0].ready = true;
        }
    }

    pub(super) fn class_members(
        &mut self,
        class: ClassId,
        def: &ast::ClassDef,
        line: usize,
    ) -> Result<(), EngineError> {
        for member in &def.members {
            self.budget.tick()?;
            match member {
                Member::Field(field) => self.declare_fields(class, field),
                Member::ClassVar(field) => self.class_var(class, field),
                Member::Nested(decls) => self.nested_members(class, decls)?,
                _ => {}
            }
        }
        let wants_destroy = def.members.iter().any(|member| {
            matches!(member, Member::Method(decl)
                if decl.kind == RoutineKind::Destructor
                    && decl.name.eq_ignore_ascii_case("destroy")
                    && !decl.class_method)
        });
        if wants_destroy {
            let base = self.program.class(class).base;
            let root = self.program.root_class(class);
            if root != class && self.chain_destructor(base).is_none() {
                self.synthesize_destroy(root, line);
            }
        }
        let mut counts: HashMap<String, usize> = HashMap::new();
        for member in &def.members {
            if let Member::Method(decl) = member {
                *counts.entry(decl.name.to_ascii_lowercase()).or_default() += 1;
            }
        }
        let overloaded: HashSet<String> = counts
            .into_iter()
            .filter(|(_, count)| *count > 1)
            .map(|(name, _)| name)
            .collect();
        for member in &def.members {
            self.budget.tick()?;
            if let Member::Method(decl) = member {
                let repeated = overloaded.contains(&decl.name.to_ascii_lowercase());
                self.declare_method(class, decl, repeated);
            }
        }
        for member in &def.members {
            match member {
                Member::Property(prop) => self.declare_property(class, prop),
                Member::ClassProperty(prop) => self.broken_member(
                    class,
                    &prop.name,
                    Code::DelphiClass,
                    "las propiedades de clase no se traducen".into(),
                    prop.line,
                ),
                _ => {}
            }
        }
        self.tracker.translated(Rule::DelphiVar, line);
        Ok(())
    }

    fn synthesize_destroy(&mut self, root: ClassId, line: usize) {
        if self.infos[root.0].members.contains_key("destroy") {
            return;
        }
        let id = RoutineId(self.program.routines.len());
        self.program.routines.push(Routine {
            display: "Destroy".into(),
            params: Vec::new(),
            locals: Vec::new(),
            returns: None,
            result: None,
            body: Vec::new(),
            public: false,
            ends_program: false,
            line,
        });
        self.program.methods.insert(
            id,
            Method {
                class: root,
                kind: MethodKind::Destructor,
                dispatch: Dispatch::Virtual,
                is_abstract: false,
                overrides: None,
                visibility: Visibility::Public,
            },
        );
        self.program.classes[root.0].methods.push(id);
        self.infos[root.0]
            .members
            .insert("destroy".into(), MemberSym::Method(id));
    }

    fn declare_fields(&mut self, class: ClassId, field: &ast::FieldDecl) {
        let resolved = match self.storage_type(&field.ty, field.line) {
            Ok(Type::Array(..)) => Err((
                Code::DelphiClass,
                "los campos de tipo arreglo no se traducen".to_string(),
            )),
            other => other,
        };
        match resolved {
            Ok(ty) => {
                for name in &field.names {
                    let id = self.program.add_var(Var {
                        display: name.clone(),
                        ty: ty.clone(),
                        kind: VarKind::Field,
                        init: None,
                        line: field.line,
                    });
                    self.mark_unsigned(id, &field.ty);
                    let info = &mut self.program.classes[class.0];
                    info.fields.push(id);
                    info.field_visibility.push(visibility(field.vis));
                    self.infos[class.0]
                        .members
                        .insert(name.to_ascii_lowercase(), MemberSym::Field(id));
                    self.tracker.translated(Rule::DelphiVar, field.line);
                }
            }
            Err((code, reason)) => {
                self.tracker.untranslated(
                    code,
                    field.line,
                    format!("{}: {reason}", field.names.join(", ")),
                    field.names.len() as u64,
                );
                self.note(code, &field.text);
                for name in &field.names {
                    self.infos[class.0].members.insert(
                        name.to_ascii_lowercase(),
                        MemberSym::Broken(code, reason.clone()),
                    );
                }
            }
        }
    }

    fn method_broken(
        &mut self,
        class: ClassId,
        decl: &ast::MethodDecl,
        repeated: bool,
        code: Code,
        reason: String,
    ) {
        let key = decl.name.to_ascii_lowercase();
        if !repeated {
            self.broken_member(class, &decl.name, code, reason, decl.line);
            return;
        }
        let arity = decl.params.iter().map(|param| param.names.len()).sum();
        self.tracker
            .warn(code, decl.line, format!("{}: {reason}", decl.name));
        self.register_broken_overload(class, &key, arity, code, reason.clone());
        self.infos[class.0]
            .members
            .entry(key)
            .or_insert(MemberSym::Broken(code, reason));
    }

    fn declare_method(&mut self, class: ClassId, decl: &ast::MethodDecl, repeated: bool) {
        let key = decl.name.to_ascii_lowercase();
        if decl.generic {
            self.method_broken(
                class,
                decl,
                repeated,
                Code::DelphiClass,
                "los métodos genéricos no se traducen".into(),
            );
            return;
        }
        let is_static = decl.class_method;
        if is_static
            && matches!(
                decl.kind,
                RoutineKind::Constructor | RoutineKind::Destructor
            )
        {
            if !self.infos[class.0].members.contains_key(&key) {
                self.method_broken(
                    class,
                    decl,
                    false,
                    Code::DelphiClass,
                    "los constructores y destructores de clase no se traducen".into(),
                );
            } else {
                self.tracker.warn(
                    Code::DelphiClass,
                    decl.line,
                    format!(
                        "{}: los constructores y destructores de clase no se traducen",
                        decl.name
                    ),
                );
            }
            return;
        }
        if is_static && decl.is_abstract {
            self.method_broken(
                class,
                decl,
                repeated,
                Code::DelphiClass,
                "los métodos de clase abstractos no se traducen".into(),
            );
            return;
        }
        let mut params = Vec::new();
        let mut broken = None;
        for param in &decl.params {
            let ty = match &param.ty {
                Some(ty) => self.signature_type(ty, true),
                None => Err((Code::DelphiUnknown, "Parámetro sin tipo".to_string())),
            };
            let ty = match ty {
                Ok(ty) => ty,
                Err(error) => {
                    broken = Some(error);
                    break;
                }
            };
            if matches!(param.mode, ParamMode::Var | ParamMode::Out) && !self.is_record(&ty) {
                self.tracker.warn(
                    Code::DelphiVarParam,
                    decl.line,
                    format!(
                        "{}: {} se recibe por valor; los cambios no vuelven al llamador",
                        decl.name,
                        param.names.join(", ")
                    ),
                );
            }
            for name in &param.names {
                let id = self.program.add_var(Var {
                    display: name.clone(),
                    ty: ty.clone(),
                    kind: VarKind::Param,
                    init: None,
                    line: decl.line,
                });
                self.mark_param(id, param.mode, &ty);
                self.mark_open_array(id, param);
                params.push(id);
            }
        }
        let returns = match &decl.returns {
            Some(ty) => match self.signature_type(ty, true) {
                Ok(ty) => Some(ty),
                Err(error) => {
                    broken = Some(error);
                    None
                }
            },
            None => None,
        };
        self.settle_opaque(broken.is_none(), decl.line);
        if let Some((code, reason)) = broken {
            self.method_broken(class, decl, repeated, code, reason);
            return;
        }
        if is_static {
            self.declare_static(class, decl, params, returns);
            return;
        }
        let base = self.program.class(class).base;
        let types: Vec<Type> = params
            .iter()
            .map(|param| self.program.var(*param).ty.clone())
            .collect();
        let signature = herencia::signature_of(&decl.params);
        let found = base.and_then(|base| self.override_target(base, &key, &types, &signature));
        let implements = found.filter(|id| {
            self.program.is_virtual(*id)
                && self
                    .program
                    .method(*id)
                    .is_some_and(|method| self.program.class(method.class).interface)
        });
        let kind = match decl.kind {
            RoutineKind::Constructor => MethodKind::Constructor,
            RoutineKind::Destructor => MethodKind::Destructor,
            _ => MethodKind::Plain,
        };
        let (dispatch, overrides) = match kind {
            MethodKind::Destructor if key == "destroy" => match self.chain_destructor(base) {
                Some(parent) => (Dispatch::Override, Some(parent)),
                None => (Dispatch::Virtual, None),
            },
            MethodKind::Constructor | MethodKind::Destructor => (Dispatch::Static, None),
            MethodKind::Plain if implements.is_some() && !self.program.class(class).interface => {
                (Dispatch::Override, implements)
            }
            MethodKind::Plain if decl.is_override => {
                match found.filter(|id| self.program.is_virtual(*id)) {
                    Some(parent) => (Dispatch::Override, Some(parent)),
                    None => {
                        let message = match self.foreign_class(class) {
                            Some(foreign) => format!(
                                "{}: redefine un método de {foreign}, que no se traduce; se trató como virtual",
                                decl.name
                            ),
                            None => format!(
                                "{}: override sin un método virtual en la clase base; se trató como virtual",
                                decl.name
                            ),
                        };
                        self.tracker.warn(Code::DelphiClass, decl.line, message);
                        (Dispatch::Virtual, None)
                    }
                }
            }
            MethodKind::Plain if decl.is_virtual => (Dispatch::Virtual, None),
            MethodKind::Plain => (Dispatch::Static, None),
        };
        let result = returns.as_ref().map(|ty| {
            self.program.add_var(Var {
                display: "Result".into(),
                ty: ty.clone(),
                kind: VarKind::Result,
                init: None,
                line: decl.line,
            })
        });
        let id = RoutineId(self.program.routines.len());
        self.program.routines.push(Routine {
            display: decl.name.clone(),
            params,
            locals: result.into_iter().collect(),
            returns,
            result,
            body: Vec::new(),
            public: false,
            ends_program: false,
            line: decl.line,
        });
        self.program.methods.insert(
            id,
            Method {
                class,
                kind,
                dispatch,
                is_abstract: decl.is_abstract,
                overrides,
                visibility: if implements.is_some() {
                    Visibility::Public
                } else {
                    visibility(decl.vis)
                },
            },
        );
        self.program.classes[class.0].methods.push(id);
        self.register_overload(
            class,
            &key,
            id,
            &decl.params,
            decl.is_overload || decl.is_override,
        );
        let keep = matches!(
            self.infos[class.0].members.get(&key),
            Some(MemberSym::Method(_) | MemberSym::Static(_))
        );
        if !keep {
            self.infos[class.0]
                .members
                .insert(key, MemberSym::Method(id));
        }
        self.tracker.apply(Rule::DelphiRoutine, decl.line);
    }

    fn declare_static(
        &mut self,
        class: ClassId,
        decl: &ast::MethodDecl,
        params: Vec<VarId>,
        returns: Option<Type>,
    ) {
        let key = decl.name.to_ascii_lowercase();
        let result = returns.as_ref().map(|ty| {
            self.program.add_var(Var {
                display: "Result".into(),
                ty: ty.clone(),
                kind: VarKind::Result,
                init: None,
                line: decl.line,
            })
        });
        let owner = &self.program.class(class).display;
        let mut chars = owner.chars();
        let owner = match (chars.next(), chars.next()) {
            (Some('T'), Some(next)) if next.is_ascii_uppercase() => &owner[1..],
            _ => owner.as_str(),
        };
        let display = format!("{owner}_{}", decl.name);
        let id = RoutineId(self.program.routines.len());
        self.program.routines.push(Routine {
            display,
            params,
            locals: result.into_iter().collect(),
            returns,
            result,
            body: Vec::new(),
            public: false,
            ends_program: false,
            line: decl.line,
        });
        self.register_static(class, id, decl.is_virtual || decl.is_override);
        self.register_overload(
            class,
            &key,
            id,
            &decl.params,
            decl.is_overload || decl.is_override,
        );
        let keep = matches!(
            self.infos[class.0].members.get(&key),
            Some(MemberSym::Method(_) | MemberSym::Static(_))
        );
        if !keep {
            self.infos[class.0]
                .members
                .insert(key, MemberSym::Static(id));
        }
        self.tracker.apply(Rule::DelphiRoutine, decl.line);
    }

    fn declare_property(&mut self, class: ClassId, prop: &ast::PropDecl) {
        if prop.indexed {
            self.broken_member(
                class,
                &prop.name,
                Code::DelphiClass,
                "las propiedades indexadas no se traducen".into(),
                prop.line,
            );
            return;
        }
        let Some(ty) = &prop.ty else {
            return;
        };
        if let Err((code, reason)) = self.signature_type(ty, true) {
            self.settle_opaque(false, prop.line);
            self.broken_member(class, &prop.name, code, reason, prop.line);
            return;
        }
        let pending = std::mem::take(&mut self.opaque_pending);
        let read = match &prop.read {
            Some(name) => match self.accessor(class, name, 0) {
                Some(access) => Some(access),
                None => {
                    self.broken_member(
                        class,
                        &prop.name,
                        Code::DelphiClass,
                        format!("el lector {name} no es un campo ni un método sin parámetros"),
                        prop.line,
                    );
                    return;
                }
            },
            None => None,
        };
        let write = match &prop.write {
            Some(name) => match self.accessor(class, name, 1) {
                Some(access) => Some(access),
                None => {
                    self.broken_member(
                        class,
                        &prop.name,
                        Code::DelphiClass,
                        format!("el escritor {name} no es un campo ni un método de un parámetro"),
                        prop.line,
                    );
                    return;
                }
            },
            None => None,
        };
        self.infos[class.0].members.insert(
            prop.name.to_ascii_lowercase(),
            MemberSym::Prop(Prop { read, write }),
        );
        self.opaque_pending = pending;
        self.settle_opaque(true, prop.line);
        self.tracker.translated(Rule::DelphiVar, prop.line);
    }

    fn accessor(&self, class: ClassId, name: &str, arity: usize) -> Option<Access> {
        match self.member(class, &name.to_ascii_lowercase())? {
            (_, MemberSym::Field(id)) => Some(Access::Field(id)),
            (_, MemberSym::Method(id)) => {
                let routine = self.program.routine(id);
                let fits = routine.params.len() == arity
                    && (arity == 1 || routine.returns.is_some())
                    && self
                        .program
                        .method(id)
                        .is_some_and(|method| method.kind == MethodKind::Plain);
                fits.then_some(Access::Method(id))
            }
            _ => None,
        }
    }

    pub(super) fn method_for_impl(
        &self,
        routine: &ast::Routine,
    ) -> Option<Result<RoutineId, (Code, String)>> {
        let owner = routine.owner.as_ref()?;
        let class = *self.class_keys.get(&owner.to_ascii_lowercase())?;
        let key = routine.name.to_ascii_lowercase();
        let found = match self.impl_target(class, routine) {
            Some(found) => found,
            None => match self.infos[class.0].members.get(&key) {
                Some(MemberSym::Method(id) | MemberSym::Static(id)) => Ok(*id),
                Some(MemberSym::Broken(code, reason)) => Err((*code, reason.clone())),
                _ => Err((
                    Code::DelphiClass,
                    format!("{} no está declarado en la clase {owner}", routine.name),
                )),
            },
        };
        Some(match found {
            Ok(id) if self.is_static(id) != routine.class_method => Err((
                Code::DelphiClass,
                if routine.class_method {
                    format!(
                        "{}: los constructores y destructores de clase no se traducen",
                        routine.name
                    )
                } else {
                    format!(
                        "{} no coincide con su declaración en la clase {owner}",
                        routine.name
                    )
                },
            )),
            other => other,
        })
    }

    pub(super) fn self_ref(&self) -> R<(Expr, ClassId)> {
        if self.in_static() {
            return skip(
                Code::DelphiClass,
                "Self en un método de clase se refiere a la clase y no se traduce",
            );
        }
        match self.frame.as_ref().and_then(|frame| frame.class) {
            Some(class) => Ok((Expr::SelfRef(class), class)),
            None => skip(Code::DelphiClass, "Self solo existe dentro de un método"),
        }
    }

    pub(super) fn class_of_name(&self, expr: &ast::Expr) -> Option<ClassId> {
        let ast::Expr::Name(name) = expr else {
            return None;
        };
        if self.lookup(name).is_some() {
            return None;
        }
        self.class_keys.get(&name.to_ascii_lowercase()).copied()
    }

    pub(super) fn check_scope(&self, id: VarId) -> R<()> {
        let in_method = self
            .frame
            .as_ref()
            .is_some_and(|frame| frame.class.is_some());
        if in_method && self.program.var(id).kind == VarKind::Global {
            return skip(
                Code::DelphiClass,
                format!(
                    "El método usa la variable global {}; pásela por parámetro o guárdela en un campo",
                    self.program.var(id).display
                ),
            );
        }
        Ok(())
    }

    pub(super) fn object_class(&self, object: &Expr, member: &str) -> R<ClassId> {
        match self.program.ty(object) {
            Type::Object(class) => Ok(class),
            Type::Opaque(name) => skip(
                Code::DelphiClass,
                format!(
                    "{member} es un miembro de {name}, un tipo que no se reconoce y se trató como opaco"
                ),
            ),
            _ => skip(
                Code::DelphiClass,
                "El acceso a campos o métodos solo se traduce sobre objetos de clases",
            ),
        }
    }

    pub(super) fn member_expr(
        &mut self,
        object: Expr,
        class: ClassId,
        name: &str,
        args: &[ast::Expr],
    ) -> R<Expr> {
        let Some((_, member)) = self.member(class, &name.to_ascii_lowercase()) else {
            return Err(self.not_member(class, name));
        };
        match member {
            MemberSym::Static(id) => {
                return self.static_expr(Some(&object), class, id, name, args);
            }
            MemberSym::Const(id) if args.is_empty() => return Ok(Expr::Var(id)),
            MemberSym::Const(_) => {
                return skip(
                    Code::DelphiClass,
                    format!("{name} es una constante, no una rutina"),
                );
            }
            MemberSym::Broken(code, reason) => return skip(code, reason),
            _ => {}
        }
        self.instance_member(&object, name)?;
        match member {
            MemberSym::Field(id) => {
                if !args.is_empty() {
                    return skip(
                        Code::DelphiClass,
                        format!("{name} es un campo, no una rutina"),
                    );
                }
                Ok(Expr::Field(Box::new(object), id))
            }
            MemberSym::Method(id) => {
                let (id, args) = self.resolve_member_call(class, id, name, args)?;
                self.same_kind(id, false, name)?;
                let routine = self.program.routine(id);
                if routine.returns.is_none()
                    || self
                        .program
                        .method(id)
                        .is_some_and(|method| method.kind != MethodKind::Plain)
                {
                    return skip(
                        Code::DelphiUnknown,
                        format!("{name} es un procedimiento y no devuelve valor"),
                    );
                }
                Ok(Expr::Method {
                    object: Box::new(object),
                    routine: id,
                    args,
                })
            }
            MemberSym::Prop(prop) => {
                if !args.is_empty() {
                    return skip(
                        Code::DelphiClass,
                        format!("{name} es una propiedad sin índice"),
                    );
                }
                match prop.read {
                    Some(Access::Field(id)) => Ok(Expr::Field(Box::new(object), id)),
                    Some(Access::Method(id)) => Ok(Expr::Method {
                        object: Box::new(object),
                        routine: id,
                        args: Vec::new(),
                    }),
                    None => skip(
                        Code::DelphiClass,
                        format!("La propiedad {name} es de solo escritura"),
                    ),
                }
            }
            MemberSym::Broken(code, reason) => skip(code, reason),
            MemberSym::Static(_) | MemberSym::Const(_) => skip(
                Code::DelphiClass,
                format!("{name} no es un miembro de instancia"),
            ),
        }
    }

    pub(super) fn member_stmt(
        &mut self,
        object: Expr,
        class: ClassId,
        name: &str,
        args: &[ast::Expr],
        line: usize,
    ) -> R<Vec<Stmt>> {
        let key = name.to_ascii_lowercase();
        let Some((_, member)) = self.member(class, &key) else {
            if key == "free" && args.is_empty() {
                return self.free_stmt(object, class, line);
            }
            return Err(self.not_member(class, name));
        };
        match member {
            MemberSym::Static(id) => self.static_stmt(Some(&object), class, id, name, args, line),
            MemberSym::Method(id) => {
                self.instance_member(&object, name)?;
                let (id, args) = self.resolve_member_call(class, id, name, args)?;
                self.same_kind(id, false, name)?;
                if self
                    .program
                    .method(id)
                    .is_some_and(|method| method.kind == MethodKind::Constructor)
                {
                    return skip(
                        Code::DelphiClass,
                        "Llamar a un constructor sobre una instancia no se traduce",
                    );
                }
                self.done(Rule::DelphiRoutine, line);
                Ok(vec![Stmt::CallMethod {
                    object,
                    routine: id,
                    args,
                }])
            }
            MemberSym::Broken(code, reason) => skip(code, reason),
            _ => skip(Code::DelphiClass, format!("{name} no es una rutina")),
        }
    }

    pub(super) fn simple_object(object: &Expr) -> bool {
        let mut pure = true;
        object.walk(&mut |inner| {
            if matches!(
                inner,
                Expr::Call(..) | Expr::Method { .. } | Expr::New { .. } | Expr::Super { .. }
            ) {
                pure = false;
            }
        });
        pure
    }

    pub(super) fn free_stmt(&mut self, object: Expr, class: ClassId, line: usize) -> R<Vec<Stmt>> {
        let Some(destroy) = self.chain_destructor(Some(class)) else {
            self.done(Rule::DelphiRoutine, line);
            return Ok(Vec::new());
        };
        if !Self::simple_object(&object) {
            return skip(
                Code::DelphiClass,
                "Free sobre una expresión compleja no se traduce",
            );
        }
        self.done(Rule::DelphiRoutine, line);
        Ok(vec![Stmt::If {
            cond: Expr::binary(BinOp::Ne, object.clone(), Expr::Nil),
            then_body: vec![Stmt::CallMethod {
                object,
                routine: destroy,
                args: Vec::new(),
            }],
            else_body: Vec::new(),
        }])
    }

    pub(super) fn free_and_nil(&mut self, args: &[ast::Expr], line: usize) -> R<Vec<Stmt>> {
        let [target] = args else {
            return skip(Code::DelphiClass, "FreeAndNil espera un argumento");
        };
        let object = self.expr(target)?;
        if let Some(mut out) = self.rtl_free(&object)? {
            out.extend(self.assign_stmt(target, Expr::Nil, line)?);
            return Ok(out);
        }
        let class = self.object_class(&object, "Free")?;
        let mut out = self.free_stmt(object, class, line)?;
        out.extend(self.assign_stmt(target, Expr::Nil, line)?);
        Ok(out)
    }

    pub(super) fn assign_stmt(
        &mut self,
        target: &ast::Expr,
        value: Expr,
        line: usize,
    ) -> R<Vec<Stmt>> {
        if let Some(out) = self.rtl_assign(target, Some(&value), None, line)? {
            return Ok(out);
        }
        if let Some(out) = self.assign_member(target, Some(&value), None, line)? {
            return Ok(out);
        }
        if let Some(out) = self.dynamic_assign(target, Some(&value), None, line)? {
            return Ok(out);
        }
        let place = self.place(target)?;
        let ty = place.ty(&self.program);
        let value = self.adapt(value, &ty);
        self.check_assignable(&ty, &value)?;
        self.done(Rule::DelphiAssign, line);
        Ok(vec![Stmt::Assign {
            place,
            value,
            round: Round::HalfUp,
        }])
    }

    pub(super) fn assign_member(
        &mut self,
        target: &ast::Expr,
        lowered: Option<&Expr>,
        source: Option<&ast::Expr>,
        line: usize,
    ) -> R<Option<Vec<Stmt>>> {
        let (object, class, name) = match target {
            ast::Expr::Inherited(Some(inner)) => {
                return self
                    .inherited_assign(inner, lowered, source, line)
                    .map(Some);
            }
            ast::Expr::Name(name) => {
                let in_class = matches!(self.lookup(name), Some(Sym::Member(_)));
                if !in_class {
                    return Ok(None);
                }
                let (object, class) = self.self_ref()?;
                (object, class, name.clone())
            }
            ast::Expr::Field(inner, name) => {
                if through_pointer(inner) || self.class_of_name(inner).is_some() {
                    return Ok(None);
                }
                let object = self.expr(inner)?;
                let class = match self.program.ty(&object) {
                    Type::Object(class) => class,
                    Type::Opaque(_) => self.object_class(&object, name)?,
                    _ => return Ok(None),
                };
                (object, class, name.clone())
            }
            _ => return Ok(None),
        };
        let Some((_, member)) = self.member(class, &name.to_ascii_lowercase()) else {
            return Err(self.not_member(class, &name));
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
            MemberSym::Method(_) | MemberSym::Static(_) => {
                return skip(
                    Code::DelphiClass,
                    format!("{name} es un método y no se asigna"),
                );
            }
            MemberSym::Const(_) => {
                return skip(
                    Code::DelphiClass,
                    format!("{name} es una constante y no se asigna"),
                );
            }
            MemberSym::Broken(code, reason) => return skip(code, reason),
        };
        self.instance_member(&object, &name)?;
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
            _ => return Ok(None),
        };
        let value = self.adapt(value, &ty);
        self.check_assignable(&ty, &value)?;
        self.done(Rule::DelphiAssign, line);
        Ok(Some(match access {
            Access::Field(field) if self.is_record(&ty) => {
                let target = Expr::Field(Box::new(object), field);
                self.record_assign(target, value).into_iter().collect()
            }
            Access::Field(field) => vec![Stmt::SetField {
                object,
                field,
                value,
                round: Round::HalfUp,
            }],
            Access::Method(routine) => vec![Stmt::CallMethod {
                object,
                routine,
                args: vec![self.copy_value(value)],
            }],
        }))
    }

    pub(super) fn new_expr(&mut self, class: ClassId, name: &str, args: &[ast::Expr]) -> R<Expr> {
        let key = name.to_ascii_lowercase();
        if key == "createfmt" && self.program.is_exception(class) {
            return self.create_fmt(class, args);
        }
        match self.member(class, &key) {
            Some((_, MemberSym::Static(id))) => self.static_expr(None, class, id, name, args),
            Some((_, MemberSym::Const(id))) if args.is_empty() => Ok(Expr::Var(id)),
            Some((_, MemberSym::Method(id)))
                if self
                    .program
                    .method(id)
                    .is_some_and(|method| method.kind == MethodKind::Constructor) =>
            {
                let cands: Vec<RoutineId> = self
                    .candidates(class, &key)
                    .into_iter()
                    .filter(|routine| {
                        self.program
                            .method(*routine)
                            .is_some_and(|method| method.kind == MethodKind::Constructor)
                    })
                    .collect();
                let (id, args) = self.pick_overload(id, cands, name, args, Some(class))?;
                if self.hidden_constructor(class, id) {
                    return skip(
                        Code::DelphiClass,
                        format!(
                            "{name} de una clase base queda oculto por un constructor homónimo de {}; no se traduce",
                            self.program.class(class).display
                        ),
                    );
                }
                Ok(Expr::New {
                    class,
                    ctor: Some(id),
                    args,
                })
            }
            Some((_, MemberSym::Broken(code, reason))) => skip(code, reason),
            None if key == "create" && args.is_empty() => Ok(Expr::New {
                class,
                ctor: None,
                args: Vec::new(),
            }),
            _ => skip(
                Code::DelphiClass,
                format!(
                    "{name} no es un constructor de {}",
                    self.program.class(class).display
                ),
            ),
        }
    }

    pub(super) fn object_call(
        &mut self,
        inner: &ast::Expr,
        name: &str,
        args: &[ast::Expr],
    ) -> R<Expr> {
        if through_pointer(inner) {
            return skip(
                Code::DelphiPointer,
                "El acceso a través de un puntero no se traduce",
            );
        }
        if let Some(found) = self.guid_member(inner, name, args) {
            return found;
        }
        if let Some(class) = self.class_of_name(inner) {
            return self.new_expr(class, name, args);
        }
        if let Some(created) = self.rtl_new(inner, name, args)? {
            return Ok(created);
        }
        let object = self.expr(inner)?;
        if let Some(found) = self.rtl_member_expr(&object, name, args)? {
            return Ok(found);
        }
        let class = self.object_class(&object, name)?;
        self.member_expr(object, class, name, args)
    }

    pub(super) fn object_call_stmt(
        &mut self,
        inner: &ast::Expr,
        name: &str,
        args: &[ast::Expr],
        line: usize,
    ) -> R<Vec<Stmt>> {
        if through_pointer(inner) {
            return skip(
                Code::DelphiPointer,
                "El acceso a través de un puntero no se traduce",
            );
        }
        if let Some(class) = self.class_of_name(inner) {
            if let Some((_, MemberSym::Static(id))) = self.member(class, &name.to_ascii_lowercase())
            {
                return self.static_stmt(None, class, id, name, args, line);
            }
            return skip(
                Code::DelphiClass,
                "Un constructor llamado como sentencia descarta el objeto; no se traduce",
            );
        }
        let object = self.expr(inner)?;
        if let Some(out) = self.rtl_member_stmt(object.clone(), name, args, line)? {
            return Ok(out);
        }
        let class = self.object_class(&object, name)?;
        self.member_stmt(object, class, name, args, line)
    }

    pub(super) fn member_read(&mut self, target: &ast::Expr) -> R<Option<Expr>> {
        match target {
            ast::Expr::Name(name) if matches!(self.lookup(name), Some(Sym::Member(_))) => {
                Ok(Some(self.expr(target)?))
            }
            ast::Expr::Field(inner, _)
                if !through_pointer(inner) && self.class_of_name(inner).is_none() =>
            {
                let object = self.expr(inner)?;
                if matches!(
                    self.program.ty(&object),
                    Type::Object(_) | Type::Opaque(_) | Type::Collection(_)
                ) {
                    Ok(Some(self.expr(target)?))
                } else {
                    Ok(None)
                }
            }
            _ => Ok(None),
        }
    }

    pub(super) fn inherited_target(
        &mut self,
        call: Option<&ast::Expr>,
    ) -> R<(Option<RoutineId>, Vec<Expr>)> {
        let (frame_class, frame_method) = match self.frame.as_ref() {
            Some(frame) => (frame.class, frame.method),
            None => (None, None),
        };
        let (Some(class), Some(method)) = (frame_class, frame_method) else {
            return skip(
                Code::DelphiClass,
                "inherited solo tiene sentido dentro de un método",
            );
        };
        let (name, args): (String, Option<&[ast::Expr]>) = match call {
            None => (self.program.routine(method).display.clone(), None),
            Some(ast::Expr::Name(name)) => (name.clone(), Some(&[])),
            Some(ast::Expr::Call(callee, args)) => match callee.as_ref() {
                ast::Expr::Name(name) => (name.clone(), Some(args.as_slice())),
                _ => return skip(Code::DelphiClass, "inherited con una forma no reconocida"),
            },
            Some(_) => return skip(Code::DelphiClass, "inherited con una forma no reconocida"),
        };
        let name = match (call, self.is_static(method)) {
            (None, true) => self
                .frame
                .as_ref()
                .and_then(|frame| frame.own.clone())
                .unwrap_or(name),
            _ => name,
        };
        let key = name.to_ascii_lowercase();
        let base = self.program.class(class).base;
        let mut cands = base
            .map(|base| self.candidates(base, &key))
            .unwrap_or_default();
        if cands.is_empty()
            && let Some(found) = base.and_then(|base| self.find_method(base, &key))
        {
            cands.push(found);
        }
        if self.in_static() {
            cands.retain(|id| self.is_static(*id));
        }
        let Some(&first) = cands.first() else {
            let lifecycle = matches!(key.as_str(), "create" | "destroy");
            return match self.foreign_class(class) {
                Some(parent) => skip(
                    Code::DelphiClass,
                    format!("inherited {name} viene de {parent}, que no se traduce"),
                ),
                None if lifecycle => Ok((None, Vec::new())),
                None => skip(
                    Code::DelphiClass,
                    format!("inherited: la clase base no define {name}"),
                ),
            };
        };
        match args {
            Some(args) => {
                let (found, lowered) = self.pick_overload(first, cands, &name, args, base)?;
                Ok((Some(found), lowered))
            }
            None => {
                let own = self.program.routine(method).params.clone();
                let types: Vec<Type> = own
                    .iter()
                    .map(|param| self.program.var(*param).ty.clone())
                    .collect();
                let same = |lower: &Self, id: &RoutineId| {
                    lower
                        .program
                        .routine(*id)
                        .params
                        .iter()
                        .map(|param| lower.program.var(*param).ty.clone())
                        .collect::<Vec<_>>()
                        == types
                };
                let by_signature = cands
                    .iter()
                    .find(|id| self.same_signature(method, **id) == Some(true))
                    .copied();
                let typed: Vec<RoutineId> =
                    cands.iter().copied().filter(|id| same(self, id)).collect();
                let found = match (by_signature, typed.as_slice()) {
                    (Some(found), _) => found,
                    (None, [found]) => *found,
                    _ => {
                        return skip(
                            Code::DelphiClass,
                            format!(
                                "inherited sin argumentos requiere los mismos parámetros que {name}"
                            ),
                        );
                    }
                };
                Ok((Some(found), own.into_iter().map(Expr::Var).collect()))
            }
        }
    }

    pub(super) fn inherited_stmt(&mut self, call: Option<&ast::Expr>, line: usize) -> R<Vec<Stmt>> {
        let (target, args) = self.inherited_target(call)?;
        self.done(Rule::DelphiRoutine, line);
        let Some(routine) = target else {
            return Ok(Vec::new());
        };
        let result = self.frame.as_ref().and_then(|frame| frame.result);
        let returns = self.program.routine(routine).returns.is_some();
        let fixed = self.is_static(routine);
        match (call.is_none(), result, returns) {
            (true, Some(result), true) => Ok(vec![Stmt::Assign {
                place: Place::scalar(result),
                value: if fixed {
                    Expr::Call(routine, args)
                } else {
                    Expr::Super { routine, args }
                },
                round: Round::Truncate,
            }]),
            _ if fixed => Ok(vec![Stmt::Call { routine, args }]),
            _ => Ok(vec![Stmt::CallSuper { routine, args }]),
        }
    }

    pub(super) fn inherited_expr(&mut self, call: Option<&ast::Expr>) -> R<Expr> {
        if let Some(ast::Expr::Name(name)) = call
            && let Some(read) = self.inherited_read(name)?
        {
            return Ok(read);
        }
        let (target, args) = self.inherited_target(call)?;
        match target {
            Some(routine) if self.program.routine(routine).returns.is_some() => {
                if self.is_static(routine) {
                    Ok(Expr::Call(routine, args))
                } else {
                    Ok(Expr::Super { routine, args })
                }
            }
            _ => skip(
                Code::DelphiClass,
                "inherited no devuelve un valor en esta posición",
            ),
        }
    }
}
