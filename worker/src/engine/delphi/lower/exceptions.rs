use std::collections::HashSet;

use super::ast::{Except, Handler};
use super::*;
use crate::engine::delphi::mentions::Mentions;

const STANDARD: &[(&str, &str)] = &[
    ("EAbort", "Exception"),
    ("EConvertError", "Exception"),
    ("EInvalidCast", "Exception"),
    ("ENotSupportedException", "Exception"),
    ("EInOutError", "Exception"),
    ("EOutOfMemory", "Exception"),
    ("EArgumentException", "Exception"),
    ("EArgumentOutOfRangeException", "EArgumentException"),
    ("EIntError", "Exception"),
    ("EDivByZero", "EIntError"),
    ("ERangeError", "EIntError"),
    ("EIntOverflow", "EIntError"),
    ("EMathError", "Exception"),
    ("EInvalidOp", "EMathError"),
    ("EZeroDivide", "EMathError"),
    ("EOverflow", "EMathError"),
    ("EUnderflow", "EMathError"),
    ("EExternal", "Exception"),
    ("EAccessViolation", "EExternal"),
];

#[derive(Default)]
pub(super) struct ExceptionState {
    depth: usize,
    pending: Vec<VarId>,
}

impl Lower<'_> {
    pub(super) fn synthesize_exceptions(&mut self, asts: &[&ast::Program]) {
        let mut seen = Mentions::default();
        let mut declared = HashSet::new();
        let mut own_encode = false;
        for ast in asts {
            seen.program(ast);
            declared.extend(ast.decls.iter().filter_map(|decl| match decl {
                Decl::Type { name, .. } => Some(name.to_ascii_lowercase()),
                _ => None,
            }));
            own_encode |= ast
                .routines
                .iter()
                .any(|routine| routine.name.eq_ignore_ascii_case("encodedate"));
        }
        if seen.names.contains("encodedate") && !own_encode {
            seen.name("EConvertError");
        }
        let wanted_root = seen.needs_root || seen.names.contains("exception");
        let wanted_standard = STANDARD
            .iter()
            .any(|(name, _)| seen.names.contains(&name.to_ascii_lowercase()));
        if !(wanted_root || wanted_standard) || declared.contains("exception") {
            return;
        }
        let root = self.exception_root_class();
        let mut known: HashSet<String> = HashSet::new();
        known.insert("exception".into());
        let mut needed: HashSet<String> = HashSet::new();
        for (name, _) in STANDARD {
            let key = name.to_ascii_lowercase();
            if seen.names.contains(&key) {
                let mut current = Some(*name);
                while let Some(item) = current {
                    needed.insert(item.to_ascii_lowercase());
                    current = STANDARD
                        .iter()
                        .find(|(candidate, _)| *candidate == item)
                        .map(|(_, parent)| *parent);
                }
            }
        }
        for (name, parent) in STANDARD {
            let key = name.to_ascii_lowercase();
            if !needed.contains(&key) || declared.contains(&key) {
                continue;
            }
            let parent_key = parent.to_ascii_lowercase();
            if !known.contains(&parent_key) {
                continue;
            }
            let base = if *parent == "Exception" {
                root
            } else {
                self.class_keys[&parent_key]
            };
            self.exception_subclass(name, base);
            known.insert(key);
        }
    }

    fn register_synthetic(&mut self, class: Class) -> ClassId {
        let id = ClassId(self.program.classes.len());
        let key = class.display.to_ascii_lowercase();
        self.program.classes.push(class);
        self.infos.push(ClassInfo {
            members: HashMap::new(),
            foreign: None,
            foreign_class: None,
            ready: true,
        });
        self.class_keys.insert(key.clone(), id);
        self.types.insert(key, Ok(Type::Object(id)));
        id
    }

    fn exception_root_class(&mut self) -> ClassId {
        let id = self.register_synthetic(Class {
            display: "Exception".into(),
            base: None,
            interface: false,
            record: false,
            exception: true,
            fields: Vec::new(),
            field_visibility: Vec::new(),
            methods: Vec::new(),
            line: 0,
        });
        let message = self.program.add_var(Var {
            display: "Message".into(),
            ty: Type::Str,
            kind: VarKind::Field,
            init: None,
            line: 0,
        });
        let text = self.program.add_var(Var {
            display: "Msg".into(),
            ty: Type::Str,
            kind: VarKind::Param,
            init: None,
            line: 0,
        });
        let create = RoutineId(self.program.routines.len());
        self.program.routines.push(Routine {
            display: "Create".into(),
            params: vec![text],
            locals: Vec::new(),
            returns: None,
            result: None,
            body: vec![Stmt::SetField {
                object: Expr::SelfRef(id),
                field: message,
                value: Expr::Var(text),
                round: Round::Truncate,
            }],
            public: false,
            ends_program: false,
            line: 0,
        });
        self.program.methods.insert(
            create,
            Method {
                class: id,
                kind: MethodKind::Constructor,
                dispatch: Dispatch::Static,
                is_abstract: false,
                overrides: None,
                visibility: Visibility::Public,
            },
        );
        let class = &mut self.program.classes[id.0];
        class.fields.push(message);
        class.field_visibility.push(Visibility::Public);
        class.methods.push(create);
        let members = &mut self.infos[id.0].members;
        members.insert("message".into(), MemberSym::Field(message));
        members.insert("create".into(), MemberSym::Method(create));
        id
    }

    fn exception_subclass(&mut self, name: &str, base: ClassId) -> ClassId {
        self.register_synthetic(Class {
            display: name.into(),
            base: Some(base),
            interface: false,
            record: false,
            exception: false,
            fields: Vec::new(),
            field_visibility: Vec::new(),
            methods: Vec::new(),
            line: 0,
        })
    }

    pub(super) fn exception_class(&self, name: &str) -> Option<ClassId> {
        let id = *self.class_keys.get(&name.to_ascii_lowercase())?;
        self.program.is_exception(id).then_some(id)
    }

    pub(super) fn create_fmt(&mut self, class: ClassId, args: &[ast::Expr]) -> R<Expr> {
        let Some(root) = self.program.exception_root() else {
            return skip(Code::DelphiClass, "CreateFmt solo existe en excepciones");
        };
        let Some((_, MemberSym::Method(create))) = self.member(root, "create") else {
            return skip(Code::DelphiClass, "CreateFmt no tiene un constructor base");
        };
        let [pattern, values] = args else {
            return skip(
                Code::DelphiClass,
                "CreateFmt espera un patrón y un arreglo literal de valores",
            );
        };
        let pattern = self.expr(pattern)?;
        let message = self.format(&[pattern], Some(values))?;
        Ok(Expr::New {
            class,
            ctor: Some(create),
            args: vec![message],
        })
    }

    pub(super) fn take_handler_vars(&mut self) -> Vec<VarId> {
        std::mem::take(&mut self.exceptions.pending)
    }

    pub(super) fn reset_handlers(&mut self) {
        self.exceptions.depth = 0;
    }

    fn rebind(&mut self, name: &str, previous: Option<Sym>) {
        let key = name.to_ascii_lowercase();
        match (&mut self.frame, previous) {
            (Some(frame), Some(sym)) => {
                frame.names.insert(key, sym);
            }
            (Some(frame), None) => {
                frame.names.remove(&key);
            }
            (None, Some(sym)) => {
                self.globals.insert(key, sym);
            }
            (None, None) => {
                self.globals.remove(&key);
            }
        }
    }

    fn handler_var(&mut self, name: &str, class: ClassId, line: usize) -> VarId {
        self.temp_var(name, Type::Object(class), line)
    }

    pub(super) fn temp_var(&mut self, name: &str, ty: Type, line: usize) -> VarId {
        let global = self.frame.is_none();
        let id = self.program.add_var(Var {
            display: name.to_string(),
            ty,
            kind: if global {
                VarKind::Global
            } else {
                VarKind::Local
            },
            init: None,
            line,
        });
        self.exceptions.pending.push(id);
        id
    }

    fn handler_class(&self, handler: &Handler) -> R<ClassId> {
        match self.exception_class(&handler.class) {
            Some(class) => Ok(class),
            None => skip(
                Code::DelphiClass,
                format!(
                    "on {}: {} no es una clase de excepción que se traduzca",
                    handler.var.as_deref().unwrap_or("_"),
                    handler.class
                ),
            ),
        }
    }

    pub(super) fn try_stmt_exceptions(
        &mut self,
        body: &[ast::Stmt],
        except: Option<&Except>,
        finally: Option<&Vec<ast::Stmt>>,
        line: usize,
    ) -> R<Vec<Stmt>> {
        let mut classes = Vec::new();
        if let Some(except) = except {
            if self.program.exception_root().is_none() {
                return skip(
                    Code::DelphiClass,
                    "El programa define su propia clase Exception; el manejo de excepciones no se traduce",
                );
            }
            for handler in &except.handlers {
                classes.push(self.handler_class(handler)?);
            }
        }
        let body = self.block(body)?;
        let stmt = match (except, finally) {
            (Some(except), _) => {
                let mut handlers = Vec::new();
                let root = self.program.exception_root();
                let mut closed = false;
                for (handler, class) in except.handlers.iter().zip(classes) {
                    handlers.push(self.handler_stmts(handler, class, line)?);
                    if Some(class) == root {
                        closed = true;
                        break;
                    }
                }
                let otherwise = except.otherwise.as_ref().filter(|_| !closed);
                if let Some(otherwise) = otherwise {
                    self.exceptions.depth += 1;
                    let lowered = self.block(otherwise);
                    self.exceptions.depth -= 1;
                    handlers.push(crate::engine::ir::Handler {
                        class: None,
                        body: lowered?,
                    });
                }
                Stmt::TryExcept { body, handlers }
            }
            (None, Some(finally)) => Stmt::TryFinally {
                body,
                finally: self.block(finally)?,
            },
            (None, None) => return Ok(body),
        };
        self.done(Rule::DelphiRoutine, line);
        Ok(vec![stmt])
    }

    fn handler_stmts(
        &mut self,
        handler: &ast::Handler,
        class: ClassId,
        line: usize,
    ) -> R<crate::engine::ir::Handler> {
        let mut body = Vec::new();
        let mut restore = None;
        if let Some(name) = &handler.var {
            let previous = self.lookup(name);
            let var = self.handler_var(name, class, handler.line.max(line));
            self.bind(name, Sym::Var(var));
            restore = Some((name.clone(), previous));
            body.push(Stmt::Assign {
                place: Place::scalar(var),
                value: Expr::Caught(class),
                round: Round::Truncate,
            });
        }
        self.exceptions.depth += 1;
        let lowered = self.stmt(&handler.body);
        self.exceptions.depth -= 1;
        if let Some((name, previous)) = restore {
            self.rebind(&name, previous);
        }
        body.extend(lowered?);
        Ok(crate::engine::ir::Handler {
            class: Some(class),
            body,
        })
    }

    pub(super) fn raise_stmt(&mut self, value: Option<&ast::Expr>, line: usize) -> R<Vec<Stmt>> {
        let Some(value) = value else {
            if self.exceptions.depth == 0 {
                return skip(
                    Code::DelphiUnknown,
                    "raise sin expresión solo se traduce dentro de un manejador except",
                );
            }
            self.done(Rule::DelphiRoutine, line);
            return Ok(vec![Stmt::Reraise]);
        };
        let lowered = self.expr(value)?;
        match self.program.ty(&lowered) {
            Type::Object(class) if self.program.is_exception(class) => {
                self.done(Rule::DelphiRoutine, line);
                Ok(vec![Stmt::Raise(lowered)])
            }
            _ => skip(
                Code::DelphiClass,
                "raise solo se traduce con un objeto de una clase de excepción",
            ),
        }
    }
}
