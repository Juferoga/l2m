use std::collections::{HashMap, HashSet};

use super::ast::{
    CaseLabel, ClassDef, Decl, Expr, Member, Param, Program, Routine, SetItem, Stmt, StmtKind,
    TypeDef, TypeRef,
};

const MAX_INSTANCES: usize = 64;

pub(super) fn spelled(ty: &TypeRef) -> String {
    match ty {
        TypeRef::Named(name) => name.clone(),
        TypeRef::Generic(name, args) => format!(
            "{name}<{}>",
            args.iter().map(spelled).collect::<Vec<_>>().join(",")
        ),
        TypeRef::Text => "string".into(),
        TypeRef::Unsupported(text) => text.clone(),
        _ => "?".into(),
    }
}

fn parsed(text: &str) -> Option<TypeRef> {
    let Some((name, rest)) = text.split_once('<') else {
        return Some(TypeRef::Named(text.to_string()));
    };
    let inner = rest.strip_suffix('>')?;
    let mut args = Vec::new();
    let mut level = 0usize;
    let mut current = String::new();
    for ch in inner.chars() {
        match ch {
            '<' => level += 1,
            '>' => level = level.checked_sub(1)?,
            ',' if level == 0 => {
                args.push(parsed(&current)?);
                current.clear();
                continue;
            }
            _ => {}
        }
        current.push(ch);
    }
    args.push(parsed(&current)?);
    Some(TypeRef::Generic(name.to_string(), args))
}

struct Template {
    name: String,
    params: Vec<String>,
    def: ClassDef,
    line: usize,
    text: String,
}

struct Pass {
    templates: HashMap<String, Template>,
    instances: HashMap<String, String>,
    pending: Vec<(String, String, Vec<TypeRef>)>,
    taken: HashSet<String>,
    leftover: Option<usize>,
}

impl Pass {
    fn instance(&mut self, ty: &TypeRef, line: usize) -> Option<String> {
        let TypeRef::Generic(name, args) = ty else {
            return None;
        };
        let key = spelled(ty).to_ascii_lowercase();
        if let Some(found) = self.instances.get(&key) {
            return Some(found.clone());
        }
        let fits = self
            .templates
            .get(&name.to_ascii_lowercase())
            .is_some_and(|template| template.params.len() == args.len());
        if !fits || self.instances.len() >= MAX_INSTANCES {
            self.leftover.get_or_insert(line);
            return None;
        }
        let mut concrete = name.clone();
        for arg in args {
            let clean: String = spelled(arg)
                .chars()
                .filter(char::is_ascii_alphanumeric)
                .collect();
            let mut chars = clean.chars();
            if let Some(first) = chars.next() {
                concrete.push(first.to_ascii_uppercase());
                concrete.extend(chars);
            }
        }
        let mut unique = concrete.clone();
        let mut counter = 2;
        while !self.taken.insert(unique.to_ascii_lowercase()) {
            unique = format!("{concrete}{counter}");
            counter += 1;
        }
        self.instances.insert(key, unique.clone());
        self.pending
            .push((name.to_ascii_lowercase(), unique.clone(), args.clone()));
        Some(unique)
    }

    fn ty(&mut self, ty: &mut TypeRef, line: usize) {
        match ty {
            TypeRef::Generic(_, args) => {
                for arg in args.iter_mut() {
                    self.ty(arg, line);
                }
                if let Some(name) = self.instance(ty, line) {
                    *ty = TypeRef::Named(name);
                }
            }
            TypeRef::Array { elem, .. } => self.ty(elem, line),
            TypeRef::Dynamic(inner) | TypeRef::Pointer(inner) => self.ty(inner, line),
            _ => {}
        }
    }

    fn params(&mut self, params: &mut [Param], line: usize) {
        for param in params {
            if let Some(ty) = &mut param.ty {
                self.ty(ty, line);
            }
        }
    }

    fn class(&mut self, def: &mut ClassDef) {
        for member in &mut def.members {
            match member {
                Member::Field(field) => self.ty(&mut field.ty, field.line),
                Member::Method(method) => {
                    self.params(&mut method.params, method.line);
                    if let Some(ty) = &mut method.returns {
                        self.ty(ty, method.line);
                    }
                }
                Member::Property(prop) => {
                    if let Some(ty) = &mut prop.ty {
                        self.ty(ty, prop.line);
                    }
                }
            }
        }
    }

    fn decls(&mut self, decls: &mut [Decl]) {
        for decl in decls {
            match decl {
                Decl::Var { ty, init, line, .. } => {
                    self.ty(ty, *line);
                    if let Some(init) = init {
                        self.expr(init, *line);
                    }
                }
                Decl::Const {
                    ty, value, line, ..
                } => {
                    if let Some(ty) = ty {
                        self.ty(ty, *line);
                    }
                    self.expr(value, *line);
                }
                Decl::Type { def, line, .. } => match def {
                    TypeDef::Alias(ty) => self.ty(ty, *line),
                    TypeDef::Class(def) if def.params.is_empty() => self.class(def),
                    _ => {}
                },
            }
        }
    }

    fn routine(&mut self, routine: &mut Routine) {
        let line = routine.line;
        self.params(&mut routine.params, line);
        if let Some(ty) = &mut routine.returns {
            self.ty(ty, line);
        }
        self.decls(&mut routine.decls);
        for nested in &mut routine.nested {
            self.routine(nested);
        }
        if let super::ast::Body::Block(stmts) = &mut routine.body {
            self.stmts(stmts);
        }
    }

    fn stmts(&mut self, stmts: &mut [Stmt]) {
        for stmt in stmts {
            self.stmt(stmt);
        }
    }

    fn stmt(&mut self, stmt: &mut Stmt) {
        let line = stmt.line;
        match &mut stmt.kind {
            StmtKind::Assign { target, value } => {
                self.expr(target, line);
                self.expr(value, line);
            }
            StmtKind::Call(expr) | StmtKind::Inherited(Some(expr)) => self.expr(expr, line),
            StmtKind::Compound(list) => self.stmts(list),
            StmtKind::If {
                cond,
                then_branch,
                else_branch,
            } => {
                self.expr(cond, line);
                self.stmt(then_branch);
                if let Some(other) = else_branch {
                    self.stmt(other);
                }
            }
            StmtKind::For { from, to, body, .. } => {
                self.expr(from, line);
                self.expr(to, line);
                self.stmt(body);
            }
            StmtKind::While { cond, body } => {
                self.expr(cond, line);
                self.stmt(body);
            }
            StmtKind::Repeat { body, until } => {
                self.stmts(body);
                self.expr(until, line);
            }
            StmtKind::Case {
                subject,
                arms,
                default,
            } => {
                self.expr(subject, line);
                for arm in arms {
                    for label in &mut arm.labels {
                        match label {
                            CaseLabel::Value(value) => self.expr(value, line),
                            CaseLabel::Range(low, high) => {
                                self.expr(low, line);
                                self.expr(high, line);
                            }
                        }
                    }
                    self.stmt(&mut arm.body);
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
                for list in [except, finally].into_iter().flatten() {
                    self.stmts(list);
                }
            }
            _ => {}
        }
    }

    fn expr(&mut self, expr: &mut Expr, line: usize) {
        match expr {
            Expr::Name(name) if name.contains('<') => {
                let resolved = parsed(name).and_then(|ty| {
                    let mut ty = ty;
                    self.ty(&mut ty, line);
                    match ty {
                        TypeRef::Named(name) => Some(name),
                        _ => None,
                    }
                });
                match resolved {
                    Some(concrete) => *name = concrete,
                    None => {
                        self.leftover.get_or_insert(line);
                    }
                }
            }
            Expr::Call(inner, args) | Expr::Index(inner, args) => {
                self.expr(inner, line);
                for arg in args {
                    self.expr(arg, line);
                }
            }
            Expr::Field(inner, _)
            | Expr::Deref(inner)
            | Expr::AddrOf(inner)
            | Expr::Unary(_, inner)
            | Expr::Inherited(Some(inner)) => self.expr(inner, line),
            Expr::Binary(_, left, right) => {
                self.expr(left, line);
                self.expr(right, line);
            }
            Expr::Set(items) => {
                for item in items {
                    match item {
                        SetItem::Value(value) => self.expr(value, line),
                        SetItem::Range(low, high) => {
                            self.expr(low, line);
                            self.expr(high, line);
                        }
                    }
                }
            }
            Expr::Width(value, width, digits) => {
                self.expr(value, line);
                self.expr(width, line);
                if let Some(digits) = digits {
                    self.expr(digits, line);
                }
            }
            _ => {}
        }
    }
}

fn substitute(ty: &mut TypeRef, map: &HashMap<String, TypeRef>) {
    match ty {
        TypeRef::Named(name) => {
            if let Some(arg) = map.get(&name.to_ascii_lowercase()) {
                *ty = arg.clone();
            }
        }
        TypeRef::Generic(_, args) => {
            for arg in args {
                substitute(arg, map);
            }
        }
        TypeRef::Array { elem, .. } => substitute(elem, map),
        TypeRef::Dynamic(inner) | TypeRef::Pointer(inner) => substitute(inner, map),
        _ => {}
    }
}

fn substitute_params(params: &mut [Param], map: &HashMap<String, TypeRef>) {
    for param in params {
        if let Some(ty) = &mut param.ty {
            substitute(ty, map);
        }
    }
}

fn substitute_class(def: &mut ClassDef, map: &HashMap<String, TypeRef>) {
    for member in &mut def.members {
        match member {
            Member::Field(field) => substitute(&mut field.ty, map),
            Member::Method(method) => {
                substitute_params(&mut method.params, map);
                if let Some(ty) = &mut method.returns {
                    substitute(ty, map);
                }
            }
            Member::Property(prop) => {
                if let Some(ty) = &mut prop.ty {
                    substitute(ty, map);
                }
            }
        }
    }
}

fn substitute_routine(routine: &mut Routine, map: &HashMap<String, TypeRef>) {
    substitute_params(&mut routine.params, map);
    if let Some(ty) = &mut routine.returns {
        substitute(ty, map);
    }
    for decl in &mut routine.decls {
        match decl {
            Decl::Var { ty, .. } => substitute(ty, map),
            Decl::Const { ty: Some(ty), .. } => substitute(ty, map),
            _ => {}
        }
    }
    for nested in &mut routine.nested {
        substitute_routine(nested, map);
    }
}

fn owned_by(routine: &Routine, template: &str, arity: usize) -> bool {
    routine
        .owner
        .as_deref()
        .is_some_and(|owner| owner.eq_ignore_ascii_case(template))
        && routine.generic.len() == arity
}

pub(super) fn expand(program: &mut Program) -> Option<usize> {
    let mut pass = Pass {
        templates: HashMap::new(),
        instances: HashMap::new(),
        pending: Vec::new(),
        taken: HashSet::new(),
        leftover: None,
    };
    for decl in &program.decls {
        if let Decl::Type { name, .. } = decl {
            pass.taken.insert(name.to_ascii_lowercase());
        }
    }
    for decl in &program.decls {
        if let Decl::Type {
            name,
            def: TypeDef::Class(def),
            line,
            text,
        } = decl
            && !def.params.is_empty()
        {
            pass.templates.insert(
                name.to_ascii_lowercase(),
                Template {
                    name: name.clone(),
                    params: def.params.clone(),
                    def: def.clone(),
                    line: *line,
                    text: text.clone(),
                },
            );
        }
    }
    pass.decls(&mut program.decls);
    for routine in &mut program.routines {
        if routine.generic.is_empty() {
            pass.routine(routine);
        }
    }
    for body in [&mut program.body, &mut program.initialization]
        .into_iter()
        .flatten()
    {
        pass.stmts(body);
    }
    let mut made: HashMap<String, Vec<Decl>> = HashMap::new();
    let mut routines = Vec::new();
    while let Some((template, concrete, args)) = pass.pending.pop() {
        let Some(found) = pass.templates.get(&template) else {
            continue;
        };
        let map: HashMap<String, TypeRef> = found
            .params
            .iter()
            .map(|param| param.to_ascii_lowercase())
            .zip(args.iter().cloned())
            .collect();
        let mut def = found.def.clone();
        let line = found.line;
        let text = found.text.clone();
        let arity = found.params.len();
        let name = found.name.clone();
        def.params = Vec::new();
        substitute_class(&mut def, &map);
        pass.class(&mut def);
        let decl = Decl::Type {
            name: concrete.clone(),
            def: TypeDef::Class(def),
            line,
            text,
        };
        let sources: Vec<Routine> = program
            .routines
            .iter()
            .filter(|routine| owned_by(routine, &name, arity))
            .cloned()
            .collect();
        made.entry(template.clone()).or_default().push(decl);
        for mut routine in sources {
            let local: HashMap<String, TypeRef> = routine
                .generic
                .iter()
                .map(|param| param.to_ascii_lowercase())
                .zip(args.iter().cloned())
                .collect();
            substitute_routine(&mut routine, &local);
            routine.owner = Some(concrete.clone());
            routine.generic = Vec::new();
            pass.routine(&mut routine);
            routines.push(routine);
        }
    }
    let mut decls = Vec::with_capacity(program.decls.len());
    for decl in program.decls.drain(..) {
        let key = match &decl {
            Decl::Type {
                name,
                def: TypeDef::Class(def),
                ..
            } if !def.params.is_empty() => Some(name.to_ascii_lowercase()),
            _ => None,
        };
        match key {
            Some(key) => match made.remove(&key) {
                Some(mut instances) => {
                    instances.reverse();
                    decls.extend(instances);
                }
                None => {
                    if let Decl::Type { line, .. } = &decl {
                        pass.leftover.get_or_insert(*line);
                    }
                    let Decl::Type {
                        name, line, text, ..
                    } = decl
                    else {
                        continue;
                    };
                    decls.push(Decl::Type {
                        name,
                        def: TypeDef::Structured("class".into()),
                        line,
                        text,
                    });
                }
            },
            None => decls.push(decl),
        }
    }
    program.decls = decls;
    let instantiated: HashSet<String> = pass
        .instances
        .keys()
        .filter_map(|key| key.split_once('<').map(|(name, _)| name.to_string()))
        .collect();
    program.routines.retain(|routine| {
        routine.generic.is_empty()
            || !routine
                .owner
                .as_deref()
                .is_some_and(|owner| instantiated.contains(&owner.to_ascii_lowercase()))
    });
    for routine in &program.routines {
        if !routine.generic.is_empty() {
            pass.leftover.get_or_insert(routine.line);
        }
    }
    program.routines.extend(routines);
    pass.leftover
}
