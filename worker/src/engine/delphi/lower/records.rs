use std::collections::{HashMap, HashSet};

use super::*;

#[derive(Default)]
pub(super) struct RecordState {
    support: HashMap<ClassId, (RoutineId, RoutineId)>,
    queue: Vec<ClassId>,
    shared_params: HashSet<VarId>,
}

impl Lower<'_> {
    pub(super) fn is_record(&self, ty: &Type) -> bool {
        self.program.is_record(ty)
    }

    pub(super) fn structured_notes(&self, keyword: &str, name: &str) -> (String, String) {
        if keyword == "record variant" {
            return (
                format!("{name} es un record con partes variantes"),
                format!(
                    "El record {name} no se traduce: records con partes variantes (case) no se traducen"
                ),
            );
        }
        (
            format!("{name} es un {keyword}"),
            format!("La declaración {keyword} {name} no se traduce"),
        )
    }

    pub(super) fn mark_param(&mut self, id: VarId, mode: ParamMode, ty: &Type) {
        if self.is_record(ty) {
            if mode != ParamMode::Value {
                self.records.shared_params.insert(id);
            }
        } else if matches!(mode, ParamMode::Var | ParamMode::Out) {
            self.program.by_ref.insert(id);
        }
    }

    pub(super) fn record_routines(&mut self, class: ClassId) -> (RoutineId, RoutineId) {
        if let Some(found) = self.records.support.get(&class) {
            return *found;
        }
        let line = self.program.class(class).line;
        let ty = Type::Object(class);
        let other = self.program.add_var(Var {
            display: "Other".into(),
            ty: ty.clone(),
            kind: VarKind::Param,
            init: None,
            line,
        });
        let assign =
            self.synthetic_method(class, "AssignFrom", vec![other], Vec::new(), None, line);
        let result = self.program.add_var(Var {
            display: "Result".into(),
            ty: ty.clone(),
            kind: VarKind::Result,
            init: None,
            line,
        });
        let copy =
            self.synthetic_method(class, "ValueCopy", Vec::new(), vec![result], Some(ty), line);
        self.program.routines[copy.0].body = vec![Stmt::CallMethod {
            object: Expr::Var(result),
            routine: assign,
            args: vec![Expr::SelfRef(class)],
        }];
        self.records.support.insert(class, (assign, copy));
        self.records.queue.push(class);
        (assign, copy)
    }

    fn synthetic_method(
        &mut self,
        class: ClassId,
        name: &str,
        params: Vec<VarId>,
        locals: Vec<VarId>,
        returns: Option<Type>,
        line: usize,
    ) -> RoutineId {
        let result = returns.as_ref().and_then(|_| locals.first().copied());
        let id = RoutineId(self.program.routines.len());
        self.program.routines.push(Routine {
            display: name.into(),
            params,
            locals,
            returns,
            result,
            body: Vec::new(),
            public: false,
            ends_program: false,
            line,
        });
        self.program.methods.insert(
            id,
            Method {
                class,
                kind: MethodKind::Plain,
                dispatch: Dispatch::Static,
                is_abstract: false,
                overrides: None,
                visibility: Visibility::Public,
            },
        );
        self.program.classes[class.0].methods.push(id);
        id
    }

    pub(super) fn finish_records(&mut self) {
        while let Some(class) = self.records.queue.pop() {
            let Some((assign, _)) = self.records.support.get(&class).copied() else {
                continue;
            };
            let other = self.program.routine(assign).params[0];
            let mut body = Vec::new();
            for field in self.program.class(class).fields.clone() {
                let ty = self.program.var(field).ty.clone();
                let source = Expr::Field(Box::new(Expr::Var(other)), field);
                match self.program.record_class(&ty) {
                    Some(inner) => {
                        let (inner_assign, _) = self.record_routines(inner);
                        body.push(Stmt::CallMethod {
                            object: Expr::Field(Box::new(Expr::SelfRef(class)), field),
                            routine: inner_assign,
                            args: vec![source],
                        });
                    }
                    None => body.push(Stmt::SetField {
                        object: Expr::SelfRef(class),
                        field,
                        value: source,
                        round: Round::Truncate,
                    }),
                }
            }
            self.program.routines[assign.0].body = body;
        }
    }

    pub(super) fn record_assign(&mut self, target: Expr, value: Expr) -> Option<Stmt> {
        let ty = self.program.ty(&target);
        let class = self.program.record_class(&ty)?;
        let (assign, _) = self.record_routines(class);
        Some(Stmt::CallMethod {
            object: target,
            routine: assign,
            args: vec![value],
        })
    }

    pub(super) fn copy_value(&mut self, value: Expr) -> Expr {
        let ty = self.program.ty(&value);
        let Some(class) = self.program.record_class(&ty) else {
            return value;
        };
        if matches!(
            value,
            Expr::New { .. } | Expr::Call(..) | Expr::Method { .. } | Expr::Super { .. }
        ) {
            return value;
        }
        let (_, copy) = self.record_routines(class);
        Expr::Method {
            object: Box::new(value),
            routine: copy,
            args: Vec::new(),
        }
    }

    pub(super) fn pass_value(&mut self, param: VarId, value: Expr) -> Expr {
        if let Some(copied) = self.copy_open_array(param, value.clone()) {
            return copied;
        }
        if self.records.shared_params.contains(&param) {
            return value;
        }
        self.copy_value(value)
    }

    pub(super) fn reject_record_compare(&self, left: &Type, right: &Type) -> R<()> {
        if self.is_record(left) || self.is_record(right) {
            return skip(
                Code::DelphiClass,
                "Los records no se comparan con operadores; compare sus campos uno a uno",
            );
        }
        Ok(())
    }
}
