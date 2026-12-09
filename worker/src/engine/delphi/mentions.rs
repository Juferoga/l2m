use std::collections::HashSet;

use super::ast::{self, Body, Decl, Member, StmtKind, TypeDef, TypeRef};

#[derive(Default)]
pub(crate) struct Mentions {
    pub(crate) names: HashSet<String>,
    pub(crate) needs_root: bool,
}

impl Mentions {
    pub(crate) fn name(&mut self, name: &str) {
        self.names.insert(name.to_ascii_lowercase());
    }

    pub(crate) fn ty(&mut self, ty: &TypeRef) {
        match ty {
            TypeRef::Named(name) => self.name(name),
            TypeRef::Generic(name, args) => {
                self.name(name);
                for arg in args {
                    self.ty(arg);
                }
            }
            TypeRef::Array { elem, .. } => self.ty(elem),
            TypeRef::Dynamic(inner) | TypeRef::Pointer(inner) => self.ty(inner),
            TypeRef::Text | TypeRef::Unsupported(_) => {}
        }
    }

    pub(crate) fn params(&mut self, params: &[ast::Param]) {
        for param in params {
            if let Some(ty) = &param.ty {
                self.ty(ty);
            }
        }
    }

    fn expr(&mut self, expr: &ast::Expr) {
        use ast::Expr as E;
        match expr {
            E::Name(name) => self.name(name),
            E::Call(callee, args) | E::Index(callee, args) => {
                self.expr(callee);
                for arg in args {
                    self.expr(arg);
                }
            }
            E::Field(inner, _) | E::Deref(inner) | E::AddrOf(inner) | E::Unary(_, inner) => {
                self.expr(inner)
            }
            E::Binary(_, left, right) => {
                self.expr(left);
                self.expr(right);
            }
            E::Set(items) => {
                for item in items {
                    match item {
                        ast::SetItem::Value(value) => self.expr(value),
                        ast::SetItem::Range(low, high) => {
                            self.expr(low);
                            self.expr(high);
                        }
                    }
                }
            }
            E::Width(value, width, precision) => {
                self.expr(value);
                self.expr(width);
                if let Some(precision) = precision {
                    self.expr(precision);
                }
            }
            E::Inherited(Some(inner)) => self.expr(inner),
            E::Int(_) | E::Real(_) | E::Str(_) | E::Inherited(None) | E::Todo(_) => {}
        }
    }

    fn stmts(&mut self, list: &[ast::Stmt]) {
        for stmt in list {
            self.stmt(stmt);
        }
    }

    fn stmt(&mut self, stmt: &ast::Stmt) {
        match &stmt.kind {
            StmtKind::Assign { target, value } => {
                self.expr(target);
                self.expr(value);
            }
            StmtKind::Call(expr) | StmtKind::Inherited(Some(expr)) => self.expr(expr),
            StmtKind::Compound(list) | StmtKind::Repeat { body: list, .. } => {
                self.stmts(list);
                if let StmtKind::Repeat { until, .. } = &stmt.kind {
                    self.expr(until);
                }
            }
            StmtKind::If {
                cond,
                then_branch,
                else_branch,
            } => {
                self.expr(cond);
                self.stmt(then_branch);
                if let Some(other) = else_branch {
                    self.stmt(other);
                }
            }
            StmtKind::For { from, to, body, .. } => {
                self.expr(from);
                self.expr(to);
                self.stmt(body);
            }
            StmtKind::ForIn {
                collection, body, ..
            } => {
                self.expr(collection);
                self.stmt(body);
            }
            StmtKind::While { cond, body } => {
                self.expr(cond);
                self.stmt(body);
            }
            StmtKind::Case {
                subject,
                arms,
                default,
            } => {
                self.expr(subject);
                for arm in arms {
                    self.stmt(&arm.body);
                }
                if let Some(default) = default {
                    self.stmts(default);
                }
            }
            StmtKind::With(inner) | StmtKind::Labeled(inner) => self.stmt(inner),
            StmtKind::Try {
                body,
                except,
                finally,
            } => {
                self.stmts(body);
                if let Some(except) = except {
                    self.needs_root = true;
                    for handler in &except.handlers {
                        self.name(&handler.class);
                        self.stmt(&handler.body);
                    }
                    if let Some(otherwise) = &except.otherwise {
                        self.stmts(otherwise);
                    }
                }
                if let Some(finally) = finally {
                    self.stmts(finally);
                }
            }
            StmtKind::Raise(value) => {
                self.needs_root = true;
                if let Some(value) = value {
                    self.expr(value);
                }
            }
            StmtKind::Empty | StmtKind::Goto | StmtKind::Asm | StmtKind::Inherited(None) => {}
        }
    }

    fn decls(&mut self, decls: &[Decl]) {
        for decl in decls {
            match decl {
                Decl::Var { ty, .. } => self.ty(ty),
                Decl::Const { ty, value, .. } => {
                    if let Some(ty) = ty {
                        self.ty(ty);
                    }
                    self.expr(value);
                }
                Decl::Type { def, .. } => match def {
                    TypeDef::Alias(ty) => self.ty(ty),
                    TypeDef::Class(class) => {
                        if let Some(base) = &class.base {
                            self.name(base);
                        }
                        for interface in &class.interfaces {
                            self.name(interface);
                        }
                        for member in &class.members {
                            match member {
                                Member::Field(field) | Member::ClassVar(field) => {
                                    self.ty(&field.ty)
                                }
                                Member::Nested(decls) => self.decls(decls),
                                Member::Method(method) => {
                                    self.params(&method.params);
                                    if let Some(ty) = &method.returns {
                                        self.ty(ty);
                                    }
                                }
                                Member::Property(property) | Member::ClassProperty(property) => {
                                    if let Some(ty) = &property.ty {
                                        self.ty(ty);
                                    }
                                }
                            }
                        }
                    }
                    TypeDef::Enum(_) | TypeDef::Structured(_) => {}
                },
            }
        }
    }

    fn routine(&mut self, routine: &ast::Routine) {
        self.params(&routine.params);
        if let Some(ty) = &routine.returns {
            self.ty(ty);
        }
        self.decls(&routine.decls);
        for nested in &routine.nested {
            self.routine(nested);
        }
        if let Body::Block(body) = &routine.body {
            self.stmts(body);
        }
    }

    pub(crate) fn program(&mut self, ast: &ast::Program) {
        self.decls(&ast.decls);
        for routine in &ast.routines {
            self.routine(routine);
        }
        if let Some(body) = &ast.body {
            self.stmts(body);
        }
        if let Some(body) = &ast.initialization {
            self.stmts(body);
        }
    }
}
