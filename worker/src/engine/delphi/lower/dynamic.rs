use std::collections::HashSet;

use super::*;

#[derive(Default)]
pub(super) struct DynamicState {
    resize: Vec<(Type, RoutineId)>,
    copy: Vec<(Type, RoutineId)>,
    literal: Vec<(Type, usize, RoutineId)>,
    open_values: HashSet<VarId>,
}

impl Lower<'_> {
    pub(super) fn dynamic_type(&mut self, inner: &TypeRef) -> TypeResult {
        let elem = self.resolve_type(inner)?;
        match elem {
            Type::Array(..) | Type::Dynamic(_) => Err((
                Code::DelphiUnknown,
                "Los arreglos dinámicos de arreglos no se traducen".into(),
            )),
            Type::Opaque(name) => Err((
                Code::DelphiClass,
                format!("Un arreglo dinámico de {name}, un tipo opaco, no se traduce"),
            )),
            Type::Unknown => Err((
                Code::DelphiUnknown,
                "El tipo de elemento del arreglo dinámico no se reconoce".into(),
            )),
            elem => Ok(Type::Dynamic(Box::new(elem))),
        }
    }

    pub(super) fn mark_open_array(&mut self, id: VarId, param: &ast::Param) {
        if param.mode == ParamMode::Value && matches!(param.ty, Some(TypeRef::Dynamic(_))) {
            self.dynamic.open_values.insert(id);
        }
    }

    pub(super) fn copy_open_array(&mut self, param: VarId, value: Expr) -> Option<Expr> {
        if !self.dynamic.open_values.contains(&param) {
            return None;
        }
        let Type::Dynamic(elem) = self.program.ty(&value) else {
            return Some(value);
        };
        if matches!(
            value,
            Expr::NewArray { .. } | Expr::Call(..) | Expr::Method { .. }
        ) {
            return Some(value);
        }
        let copy = self.copy_routine(&elem);
        Some(Expr::Call(copy, vec![value]))
    }

    pub(super) fn empty_array(&self, value: Expr, ty: &Type) -> Expr {
        match (ty, &value) {
            (Type::Dynamic(elem), Expr::Nil) => Expr::NewArray {
                elem: (**elem).clone(),
                len: Box::new(Expr::Int(0)),
            },
            _ => value,
        }
    }

    pub(super) fn check_dynamic(&self, ty: &Type, value: &Type) -> Option<bool> {
        match (ty, value) {
            (Type::Dynamic(target), Type::Dynamic(actual)) => Some(target == actual),
            (Type::Dynamic(_), Type::Unknown) => Some(true),
            (Type::Dynamic(_), _) | (_, Type::Dynamic(_)) => Some(false),
            _ => None,
        }
    }

    pub(super) fn dynamic_compare(
        &self,
        op: BinOp,
        left: &Expr,
        right: &Expr,
        lt: &Type,
        rt: &Type,
    ) -> R<Option<Expr>> {
        let dynamic = |ty: &Type| matches!(ty, Type::Dynamic(_));
        if !dynamic(lt) && !dynamic(rt) {
            return Ok(None);
        }
        if matches!(op, BinOp::Eq | BinOp::Ne) {
            let array = match (left, right) {
                (array, Expr::Nil) if dynamic(lt) => Some(array),
                (Expr::Nil, array) if dynamic(rt) => Some(array),
                _ => None,
            };
            if let Some(array) = array {
                return Ok(Some(Expr::binary(
                    op,
                    Expr::Builtin(Builtin::ArrayLength, vec![array.clone()]),
                    Expr::Int(0),
                )));
            }
        }
        skip(
            Code::DelphiUnknown,
            "Los arreglos dinámicos no se comparan con = ni <>; compare Length o sus elementos",
        )
    }

    fn element_tag(&self, elem: &Type) -> String {
        match elem {
            Type::Int => "Integer".into(),
            Type::Long => "Int64".into(),
            Type::Float => "Double".into(),
            Type::Str => "String".into(),
            Type::Bool => "Boolean".into(),
            Type::Decimal(_) => "Currency".into(),
            Type::Object(class) => self.program.class(*class).display.clone(),
            _ => "Item".into(),
        }
    }

    fn helper(
        &mut self,
        name: String,
        params: Vec<VarId>,
        locals: Vec<VarId>,
        returns: Type,
        body: Vec<Stmt>,
    ) -> RoutineId {
        let id = RoutineId(self.program.routines.len());
        let result = locals.first().copied();
        self.program.routines.push(Routine {
            display: name,
            params,
            locals,
            returns: Some(returns),
            result,
            body,
            public: false,
            ends_program: false,
            line: 1,
        });
        id
    }

    fn helper_var(&mut self, display: &str, ty: Type, kind: VarKind) -> VarId {
        self.program.add_var(Var {
            display: display.into(),
            ty,
            kind,
            init: None,
            line: 1,
        })
    }

    fn store_element(&mut self, array: VarId, index: Expr, value: Expr, elem: &Type) -> Stmt {
        match self.program.record_class(elem) {
            Some(class) => {
                let (assign, _) = self.record_routines(class);
                Stmt::CallMethod {
                    object: Expr::Elem(Box::new(Expr::Var(array)), Box::new(index)),
                    routine: assign,
                    args: vec![value],
                }
            }
            None => Stmt::SetElem {
                array: Expr::Var(array),
                index,
                value,
                round: Round::Truncate,
            },
        }
    }

    pub(super) fn resize_routine(&mut self, elem: &Type) -> RoutineId {
        if let Some((_, id)) = self.dynamic.resize.iter().find(|(ty, _)| ty == elem) {
            return *id;
        }
        let array = Type::Dynamic(Box::new(elem.clone()));
        let source = self.helper_var("Source", array.clone(), VarKind::Param);
        let length = self.helper_var("Length", Type::Int, VarKind::Param);
        let result = self.helper_var("Result", array, VarKind::Result);
        let count = self.helper_var("Count", Type::Int, VarKind::Local);
        let position = self.helper_var("Position", Type::Int, VarKind::Local);
        let moved = self.store_element(
            result,
            Expr::Var(position),
            Expr::Elem(Box::new(Expr::Var(source)), Box::new(Expr::Var(position))),
            elem,
        );
        let body = vec![
            Stmt::Assign {
                place: Place::scalar(result),
                value: Expr::NewArray {
                    elem: elem.clone(),
                    len: Box::new(Expr::Var(length)),
                },
                round: Round::Truncate,
            },
            Stmt::Assign {
                place: Place::scalar(count),
                value: Expr::Builtin(Builtin::ArrayLength, vec![Expr::Var(source)]),
                round: Round::Truncate,
            },
            Stmt::If {
                cond: Expr::binary(BinOp::Gt, Expr::Var(count), Expr::Var(length)),
                then_body: vec![Stmt::Assign {
                    place: Place::scalar(count),
                    value: Expr::Var(length),
                    round: Round::Truncate,
                }],
                else_body: Vec::new(),
            },
            Stmt::For {
                var: position,
                from: Expr::Int(0),
                to: Expr::binary(BinOp::Sub, Expr::Var(count), Expr::Int(1)),
                step: 1,
                body: vec![moved],
            },
        ];
        let name = format!("Resize{}Array", self.element_tag(elem));
        let id = self.helper(
            name,
            vec![source, length],
            vec![result, count, position],
            Type::Dynamic(Box::new(elem.clone())),
            body,
        );
        self.dynamic.resize.push((elem.clone(), id));
        id
    }

    pub(super) fn copy_routine(&mut self, elem: &Type) -> RoutineId {
        if let Some((_, id)) = self.dynamic.copy.iter().find(|(ty, _)| ty == elem) {
            return *id;
        }
        let resize = self.resize_routine(elem);
        let array = Type::Dynamic(Box::new(elem.clone()));
        let source = self.helper_var("Source", array.clone(), VarKind::Param);
        let result = self.helper_var("Result", array, VarKind::Result);
        let body = vec![Stmt::Assign {
            place: Place::scalar(result),
            value: Expr::Call(
                resize,
                vec![
                    Expr::Var(source),
                    Expr::Builtin(Builtin::ArrayLength, vec![Expr::Var(source)]),
                ],
            ),
            round: Round::Truncate,
        }];
        let name = format!("Copy{}Array", self.element_tag(elem));
        let id = self.helper(
            name,
            vec![source],
            vec![result],
            Type::Dynamic(Box::new(elem.clone())),
            body,
        );
        self.dynamic.copy.push((elem.clone(), id));
        id
    }

    fn literal_routine(&mut self, elem: &Type, count: usize) -> RoutineId {
        if let Some((_, _, id)) = self
            .dynamic
            .literal
            .iter()
            .find(|(ty, size, _)| ty == elem && *size == count)
        {
            return *id;
        }
        let array = Type::Dynamic(Box::new(elem.clone()));
        let items: Vec<VarId> = (0..count)
            .map(|position| {
                self.helper_var(&format!("Item{position}"), elem.clone(), VarKind::Param)
            })
            .collect();
        let result = self.helper_var("Result", array.clone(), VarKind::Result);
        let mut body = vec![Stmt::Assign {
            place: Place::scalar(result),
            value: Expr::NewArray {
                elem: elem.clone(),
                len: Box::new(Expr::Int(count as i64)),
            },
            round: Round::Truncate,
        }];
        for (position, item) in items.iter().enumerate() {
            let store =
                self.store_element(result, Expr::Int(position as i64), Expr::Var(*item), elem);
            body.push(store);
        }
        let name = format!("ArrayOf{}{count}", self.element_tag(elem));
        let id = self.helper(name, items, vec![result], array, body);
        self.dynamic.literal.push((elem.clone(), count, id));
        id
    }

    pub(super) fn expr_as(&mut self, value: &ast::Expr, ty: &Type) -> R<Expr> {
        let (ast::Expr::Set(items), Type::Dynamic(elem)) = (value, ty) else {
            return self.expr(value);
        };
        let mut values = Vec::new();
        for item in items {
            match item {
                SetItem::Value(inner) => {
                    let lowered = self.expr(inner)?;
                    let lowered = self.adapt(lowered, elem);
                    self.check_assignable(elem, &lowered)?;
                    values.push(lowered);
                }
                SetItem::Range(..) => {
                    return skip(
                        Code::DelphiUnknown,
                        "Un literal de arreglo con rangos no se traduce",
                    );
                }
            }
        }
        if values.is_empty() {
            return Ok(Expr::NewArray {
                elem: (**elem).clone(),
                len: Box::new(Expr::Int(0)),
            });
        }
        let routine = self.literal_routine(elem, values.len());
        Ok(Expr::Call(routine, values))
    }

    fn dynamic_base(&mut self, inner: &ast::Expr) -> R<Option<Expr>> {
        if through_pointer(inner) {
            return Ok(None);
        }
        match inner {
            ast::Expr::Name(name) => match self.lookup(name) {
                Some(Sym::Var(id)) if matches!(self.program.var(id).ty, Type::Dynamic(_)) => {
                    self.check_scope(id)?;
                    Ok(Some(Expr::Var(id)))
                }
                Some(Sym::Member(_)) => self.dynamic_candidate(inner),
                _ if self.is_result_name(name) => self.dynamic_candidate(inner),
                _ => Ok(None),
            },
            ast::Expr::Field(..) | ast::Expr::Call(..) => self.dynamic_candidate(inner),
            _ => Ok(None),
        }
    }

    fn is_result_name(&self, name: &str) -> bool {
        self.frame.as_ref().is_some_and(|frame| {
            frame.function && frame.own.as_deref() == Some(&name.to_ascii_lowercase())
        })
    }

    fn dynamic_candidate(&mut self, inner: &ast::Expr) -> R<Option<Expr>> {
        match self.expr(inner) {
            Ok(base) if matches!(self.program.ty(&base), Type::Dynamic(_)) => Ok(Some(base)),
            Ok(_) | Err(Fail::Skip(..)) => Ok(None),
            Err(error) => Err(error),
        }
    }

    pub(super) fn dynamic_read(
        &mut self,
        inner: &ast::Expr,
        args: &[ast::Expr],
    ) -> R<Option<Expr>> {
        let Some(base) = self.dynamic_base(inner)? else {
            return Ok(None);
        };
        if args.len() != 1 {
            return skip(
                Code::DelphiUnknown,
                "Un arreglo dinámico requiere un solo índice",
            );
        }
        let index = self.ordinal(&args[0])?;
        Ok(Some(Expr::Elem(Box::new(base), Box::new(index))))
    }

    pub(super) fn dynamic_assign(
        &mut self,
        target: &ast::Expr,
        lowered: Option<&Expr>,
        source: Option<&ast::Expr>,
        line: usize,
    ) -> R<Option<Vec<Stmt>>> {
        let ast::Expr::Index(inner, args) = target else {
            return Ok(None);
        };
        let Some(base) = self.dynamic_base(inner)? else {
            return Ok(None);
        };
        if args.len() != 1 {
            return skip(
                Code::DelphiUnknown,
                "Un arreglo dinámico requiere un solo índice",
            );
        }
        let index = self.ordinal(&args[0])?;
        let ty = self
            .program
            .ty(&Expr::Elem(Box::new(base.clone()), Box::new(index.clone())));
        let value = match (lowered, source) {
            (Some(value), _) => value.clone(),
            (None, Some(source)) => self.expr_as(source, &ty)?,
            _ => return Ok(None),
        };
        let value = self.adapt(value, &ty);
        self.check_assignable(&ty, &value)?;
        self.done(Rule::DelphiAssign, line);
        let element = Expr::Elem(Box::new(base.clone()), Box::new(index.clone()));
        if self.is_record(&ty) {
            return Ok(Some(
                self.record_assign(element, value).into_iter().collect(),
            ));
        }
        Ok(Some(vec![Stmt::SetElem {
            array: base,
            index,
            value,
            round: Round::HalfUp,
        }]))
    }

    pub(super) fn dynamic_step(
        &mut self,
        target: &ast::Expr,
        amount: Option<&ast::Expr>,
        up: bool,
        line: usize,
    ) -> R<Option<Vec<Stmt>>> {
        let ast::Expr::Index(inner, args) = target else {
            return Ok(None);
        };
        let Some(base) = self.dynamic_base(inner)? else {
            return Ok(None);
        };
        let [position] = args.as_slice() else {
            return skip(
                Code::DelphiUnknown,
                "Un arreglo dinámico requiere un solo índice",
            );
        };
        let index = self.ordinal(position)?;
        let element = Expr::Elem(Box::new(base.clone()), Box::new(index.clone()));
        if !self.program.ty(&element).is_integral() {
            return skip(Code::DelphiUnknown, "Inc y Dec sobre un valor no entero");
        }
        let amount = match amount {
            Some(amount) => self.ordinal(amount)?,
            None => Expr::Int(1),
        };
        let op = if up { BinOp::Add } else { BinOp::Sub };
        self.done(Rule::DelphiAssign, line);
        Ok(Some(vec![Stmt::SetElem {
            array: base,
            index,
            value: Expr::binary(op, element, amount),
            round: Round::Truncate,
        }]))
    }

    pub(super) fn dynamic_call(
        &mut self,
        key: &str,
        name: &str,
        lowered: &[Expr],
    ) -> R<Option<Expr>> {
        let Some(first) = lowered.first() else {
            return Ok(None);
        };
        let Type::Dynamic(elem) = self.program.ty(first) else {
            return Ok(None);
        };
        let single = lowered.len() == 1;
        match key {
            "length" if single => Ok(Some(Expr::Builtin(
                Builtin::ArrayLength,
                vec![first.clone()],
            ))),
            "low" if single => Ok(Some(Expr::Int(0))),
            "high" if single => Ok(Some(Expr::binary(
                BinOp::Sub,
                Expr::Builtin(Builtin::ArrayLength, vec![first.clone()]),
                Expr::Int(1),
            ))),
            "copy" if single => {
                let routine = self.copy_routine(&elem);
                Ok(Some(Expr::Call(routine, vec![first.clone()])))
            }
            "length" | "low" | "high" | "copy" => skip(
                Code::DelphiUnknown,
                format!("{name} con estos argumentos sobre un arreglo dinámico no se traduce"),
            ),
            _ => Ok(None),
        }
    }

    pub(super) fn set_length(&mut self, args: &[ast::Expr], line: usize) -> R<Vec<Stmt>> {
        let [target, length] = args else {
            return skip(
                Code::DelphiUnknown,
                "SetLength con varias dimensiones no se traduce",
            );
        };
        let array = self.expr(target)?;
        let Type::Dynamic(elem) = self.program.ty(&array) else {
            return skip(
                Code::DelphiUnknown,
                "SetLength solo se traduce sobre arreglos dinámicos",
            );
        };
        let length = self.ordinal(length)?;
        if !self.program.ty(&length).is_integral() {
            return skip(
                Code::DelphiUnknown,
                "SetLength requiere una longitud entera",
            );
        }
        let routine = self.resize_routine(&elem);
        let value = Expr::Call(routine, vec![array.clone(), length]);
        self.done(Rule::DelphiAssign, line);
        match array {
            Expr::Var(id) => {
                if self.program.var(id).kind == VarKind::Const {
                    return skip(Code::DelphiUnknown, "SetLength sobre una constante");
                }
                Ok(vec![Stmt::Assign {
                    place: Place::scalar(id),
                    value,
                    round: Round::Truncate,
                }])
            }
            Expr::Field(object, field) => Ok(vec![Stmt::SetField {
                object: *object,
                field,
                value,
                round: Round::Truncate,
            }]),
            _ => skip(
                Code::DelphiClass,
                "SetLength sobre una propiedad o una expresión no se traduce",
            ),
        }
    }
}
