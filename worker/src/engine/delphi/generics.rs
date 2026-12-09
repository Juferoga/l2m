use std::collections::{HashMap, HashSet};

use super::ast::{
    Body, CaseLabel, ClassDef, Decl, Expr, Member, Param, Program, Routine, SetItem, Stmt,
    StmtKind, TypeDef, TypeRef,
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

pub(super) fn parsed(text: &str) -> Option<TypeRef> {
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
    routine_templates: HashMap<String, Routine>,
    instances: HashMap<String, String>,
    routine_instances: HashMap<String, String>,
    pending: Vec<(String, String, Vec<TypeRef>)>,
    pending_routines: Vec<(String, String, Vec<TypeRef>)>,
    taken: HashSet<String>,
    leftover: Option<usize>,
}

impl Pass {
    fn unique_name(&mut self, base: &str, args: &[TypeRef]) -> String {
        let mut concrete = base.to_string();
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
        unique
    }

    fn instance(&mut self, ty: &TypeRef, line: usize, record_leftover: bool) -> Option<String> {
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
        if !fits && super::lower::rtl_clases::rtl_generic(name, args.len()) {
            return None;
        }
        if !fits || self.instances.len() + self.routine_instances.len() >= MAX_INSTANCES {
            if record_leftover {
                self.leftover.get_or_insert(line);
            }
            return None;
        }
        let unique = self.unique_name(name, args);
        self.instances.insert(key, unique.clone());
        self.pending
            .push((name.to_ascii_lowercase(), unique.clone(), args.clone()));
        Some(unique)
    }

    fn routine_instance(&mut self, ty: &TypeRef, line: usize) -> Option<String> {
        let TypeRef::Generic(name, args) = ty else {
            return None;
        };
        let key = spelled(ty).to_ascii_lowercase();
        if let Some(found) = self.routine_instances.get(&key) {
            return Some(found.clone());
        }
        let fits = self
            .routine_templates
            .get(&name.to_ascii_lowercase())
            .is_some_and(|routine| routine.generic.len() == args.len());
        if !fits && super::lower::rtl_clases::rtl_generic(name, args.len()) {
            return None;
        }
        if !fits || self.instances.len() + self.routine_instances.len() >= MAX_INSTANCES {
            self.leftover.get_or_insert(line);
            return None;
        }
        let unique = self.unique_name(name, args);
        self.routine_instances.insert(key, unique.clone());
        self.pending_routines
            .push((name.to_ascii_lowercase(), unique.clone(), args.clone()));
        Some(unique)
    }

    fn ty(&mut self, ty: &mut TypeRef, line: usize) {
        match ty {
            TypeRef::Generic(_, args) => {
                for arg in args.iter_mut() {
                    self.ty(arg, line);
                }
                if let Some(name) = self.instance(ty, line, true) {
                    *ty = TypeRef::Named(name);
                }
            }
            TypeRef::Array { elem, .. } => self.ty(elem, line),
            TypeRef::Dynamic(inner) | TypeRef::Pointer(inner) => self.ty(inner, line),
            _ => {}
        }
    }

    fn resolve_parent(&mut self, name: &mut String, line: usize) {
        if !name.contains('<') {
            return;
        }
        if let Some(mut ty) = parsed(name) {
            self.ty(&mut ty, line);
            if let TypeRef::Named(concrete) = ty {
                *name = concrete;
            }
        }
    }

    fn params(&mut self, params: &mut [Param], line: usize) {
        for param in params {
            if let Some(ty) = &mut param.ty {
                self.ty(ty, line);
            }
        }
    }

    fn class(&mut self, def: &mut ClassDef, line: usize) {
        if let Some(base) = &mut def.base {
            self.resolve_parent(base, line);
        }
        for iface in &mut def.interfaces {
            self.resolve_parent(iface, line);
        }
        for member in &mut def.members {
            match member {
                Member::Field(field) | Member::ClassVar(field) => {
                    self.ty(&mut field.ty, field.line)
                }
                Member::Method(method) => {
                    self.params(&mut method.params, method.line);
                    if let Some(ty) = &mut method.returns {
                        self.ty(ty, method.line);
                    }
                }
                Member::Property(prop) | Member::ClassProperty(prop) => {
                    if let Some(ty) = &mut prop.ty {
                        self.ty(ty, prop.line);
                    }
                }
                Member::Nested(_) => {}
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
                    TypeDef::Class(def) if def.params.is_empty() => self.class(def, *line),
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
            StmtKind::Call(expr)
            | StmtKind::Inherited(Some(expr))
            | StmtKind::Raise(Some(expr)) => self.expr(expr, line),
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
            StmtKind::ForIn {
                collection, body, ..
            } => {
                self.expr(collection, line);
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
                if let Some(except) = except {
                    for handler in &mut except.handlers {
                        self.stmt(&mut handler.body);
                    }
                    if let Some(otherwise) = &mut except.otherwise {
                        self.stmts(otherwise);
                    }
                }
                if let Some(finally) = finally {
                    self.stmts(finally);
                }
            }
            _ => {}
        }
    }

    fn expr(&mut self, expr: &mut Expr, line: usize) {
        match expr {
            Expr::Name(name) if name.contains('<') => {
                let resolved = parsed(name).and_then(|mut ty| {
                    if let TypeRef::Generic(_, args) = &mut ty {
                        for arg in args.iter_mut() {
                            self.ty(arg, line);
                        }
                    }
                    if let Some(concrete) = self.instance(&ty, line, false) {
                        return Some(concrete);
                    }
                    if rtl_leftover(&spelled(&ty)) {
                        return Some(spelled(&ty));
                    }
                    self.routine_instance(&ty, line)
                });
                match resolved {
                    Some(concrete) => *name = concrete,
                    None if rtl_leftover(name) => {}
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

fn rtl_leftover(name: &str) -> bool {
    matches!(
        parsed(name),
        Some(TypeRef::Generic(base, args)) if super::lower::rtl_clases::rtl_generic(&base, args.len())
    )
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

fn substitute_parent(name: &mut String, map: &HashMap<String, TypeRef>) {
    if !name.contains('<') {
        return;
    }
    if let Some(mut ty) = parsed(name) {
        substitute(&mut ty, map);
        *name = spelled(&ty);
    }
}

fn substitute_class(def: &mut ClassDef, map: &HashMap<String, TypeRef>) {
    if let Some(base) = &mut def.base {
        substitute_parent(base, map);
    }
    for iface in &mut def.interfaces {
        substitute_parent(iface, map);
    }
    for member in &mut def.members {
        match member {
            Member::Field(field) | Member::ClassVar(field) => substitute(&mut field.ty, map),
            Member::Method(method) => {
                substitute_params(&mut method.params, map);
                if let Some(ty) = &mut method.returns {
                    substitute(ty, map);
                }
            }
            Member::Property(prop) | Member::ClassProperty(prop) => {
                if let Some(ty) = &mut prop.ty {
                    substitute(ty, map);
                }
            }
            Member::Nested(_) => {}
        }
    }
}

fn substitute_expr(expr: &mut Expr, map: &HashMap<String, TypeRef>) {
    match expr {
        Expr::Name(name) if name.contains('<') => substitute_parent(name, map),
        Expr::Call(inner, args) | Expr::Index(inner, args) => {
            substitute_expr(inner, map);
            for arg in args {
                substitute_expr(arg, map);
            }
        }
        Expr::Field(inner, _)
        | Expr::Deref(inner)
        | Expr::AddrOf(inner)
        | Expr::Unary(_, inner)
        | Expr::Inherited(Some(inner)) => substitute_expr(inner, map),
        Expr::Binary(_, left, right) => {
            substitute_expr(left, map);
            substitute_expr(right, map);
        }
        Expr::Set(items) => {
            for item in items {
                match item {
                    SetItem::Value(value) => substitute_expr(value, map),
                    SetItem::Range(low, high) => {
                        substitute_expr(low, map);
                        substitute_expr(high, map);
                    }
                }
            }
        }
        Expr::Width(value, width, digits) => {
            substitute_expr(value, map);
            substitute_expr(width, map);
            if let Some(digits) = digits {
                substitute_expr(digits, map);
            }
        }
        _ => {}
    }
}

fn substitute_stmts(stmts: &mut [Stmt], map: &HashMap<String, TypeRef>) {
    for stmt in stmts {
        substitute_stmt(stmt, map);
    }
}

fn substitute_stmt(stmt: &mut Stmt, map: &HashMap<String, TypeRef>) {
    match &mut stmt.kind {
        StmtKind::Assign { target, value } => {
            substitute_expr(target, map);
            substitute_expr(value, map);
        }
        StmtKind::Call(expr) | StmtKind::Inherited(Some(expr)) | StmtKind::Raise(Some(expr)) => {
            substitute_expr(expr, map)
        }
        StmtKind::Compound(list) => substitute_stmts(list, map),
        StmtKind::If {
            cond,
            then_branch,
            else_branch,
        } => {
            substitute_expr(cond, map);
            substitute_stmt(then_branch, map);
            if let Some(other) = else_branch {
                substitute_stmt(other, map);
            }
        }
        StmtKind::For { from, to, body, .. } => {
            substitute_expr(from, map);
            substitute_expr(to, map);
            substitute_stmt(body, map);
        }
        StmtKind::ForIn {
            collection, body, ..
        } => {
            substitute_expr(collection, map);
            substitute_stmt(body, map);
        }
        StmtKind::While { cond, body } => {
            substitute_expr(cond, map);
            substitute_stmt(body, map);
        }
        StmtKind::Repeat { body, until } => {
            substitute_stmts(body, map);
            substitute_expr(until, map);
        }
        StmtKind::Case {
            subject,
            arms,
            default,
        } => {
            substitute_expr(subject, map);
            for arm in arms {
                for label in &mut arm.labels {
                    match label {
                        CaseLabel::Value(value) => substitute_expr(value, map),
                        CaseLabel::Range(low, high) => {
                            substitute_expr(low, map);
                            substitute_expr(high, map);
                        }
                    }
                }
                substitute_stmt(&mut arm.body, map);
            }
            if let Some(default) = default {
                substitute_stmts(default, map);
            }
        }
        StmtKind::With(inner) | StmtKind::Labeled(inner) => substitute_stmt(inner, map),
        StmtKind::Try {
            body,
            except,
            finally,
        } => {
            substitute_stmts(body, map);
            if let Some(except) = except {
                for handler in &mut except.handlers {
                    substitute_stmt(&mut handler.body, map);
                }
                if let Some(otherwise) = &mut except.otherwise {
                    substitute_stmts(otherwise, map);
                }
            }
            if let Some(finally) = finally {
                substitute_stmts(finally, map);
            }
        }
        _ => {}
    }
}

fn substitute_routine(routine: &mut Routine, map: &HashMap<String, TypeRef>) {
    substitute_params(&mut routine.params, map);
    if let Some(ty) = &mut routine.returns {
        substitute(ty, map);
    }
    for decl in &mut routine.decls {
        match decl {
            Decl::Var { ty, init, .. } => {
                substitute(ty, map);
                if let Some(init) = init {
                    substitute_expr(init, map);
                }
            }
            Decl::Const { ty, value, .. } => {
                if let Some(ty) = ty {
                    substitute(ty, map);
                }
                substitute_expr(value, map);
            }
            Decl::Type {
                def: TypeDef::Alias(ty),
                ..
            } => substitute(ty, map),
            _ => {}
        }
    }
    for nested in &mut routine.nested {
        substitute_routine(nested, map);
    }
    if let Body::Block(stmts) = &mut routine.body {
        substitute_stmts(stmts, map);
    }
}

fn owned_by(
    routine: &Routine,
    template: &str,
    arity: usize,
    concrete_classes: &HashSet<String>,
) -> bool {
    let Some(owner) = routine.owner.as_deref() else {
        return false;
    };
    if !owner.eq_ignore_ascii_case(template) {
        return false;
    }
    routine.generic.len() == arity
        || (routine.generic.is_empty() && !concrete_classes.contains(&owner.to_ascii_lowercase()))
}

fn is_template_method(
    routine: &Routine,
    templates: &HashMap<String, Template>,
    concrete_classes: &HashSet<String>,
) -> bool {
    let Some(owner) = routine.owner.as_deref() else {
        return false;
    };
    let key = owner.to_ascii_lowercase();
    let Some(template) = templates.get(&key) else {
        return false;
    };
    routine.generic.len() == template.params.len()
        || (routine.generic.is_empty() && !concrete_classes.contains(&key))
}

pub(super) fn expand(program: &mut Program) -> Option<usize> {
    let mut pass = Pass {
        templates: HashMap::new(),
        routine_templates: HashMap::new(),
        instances: HashMap::new(),
        routine_instances: HashMap::new(),
        pending: Vec::new(),
        pending_routines: Vec::new(),
        taken: HashSet::new(),
        leftover: None,
    };
    let mut concrete_classes = HashSet::new();
    for decl in &program.decls {
        if let Decl::Type { name, def, .. } = decl {
            let key = name.to_ascii_lowercase();
            pass.taken.insert(key.clone());
            if let TypeDef::Class(def) = def
                && def.params.is_empty()
            {
                concrete_classes.insert(key);
            }
        }
    }
    for routine in &program.routines {
        if routine.owner.is_none() {
            pass.taken.insert(routine.name.to_ascii_lowercase());
            if !routine.generic.is_empty() && matches!(routine.body, Body::Block(_)) {
                pass.routine_templates
                    .entry(routine.name.to_ascii_lowercase())
                    .or_insert_with(|| routine.clone());
            }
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
        if routine.generic.is_empty()
            && !is_template_method(routine, &pass.templates, &concrete_classes)
        {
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
    while !pass.pending.is_empty() || !pass.pending_routines.is_empty() {
        while let Some((template, concrete, args)) = pass.pending.pop() {
            let Some(found) = pass.templates.get(&template) else {
                continue;
            };
            let found_params = found.params.clone();
            let mut map: HashMap<String, TypeRef> = HashMap::new();
            map.insert(template.clone(), TypeRef::Named(concrete.clone()));
            for (param, arg) in found_params.iter().zip(args.iter()) {
                map.insert(param.to_ascii_lowercase(), arg.clone());
            }
            let mut def = found.def.clone();
            let line = found.line;
            let text = found.text.clone();
            let arity = found_params.len();
            let name = found.name.clone();
            def.params = Vec::new();
            substitute_class(&mut def, &map);
            pass.class(&mut def, line);
            let decl = Decl::Type {
                name: concrete.clone(),
                def: TypeDef::Class(def),
                line,
                text,
            };
            let sources: Vec<Routine> = program
                .routines
                .iter()
                .filter(|routine| owned_by(routine, &name, arity, &concrete_classes))
                .cloned()
                .collect();
            made.entry(template.clone()).or_default().push(decl);
            for mut routine in sources {
                let param_names = if routine.generic.is_empty() {
                    &found_params
                } else {
                    &routine.generic
                };
                let mut local: HashMap<String, TypeRef> = HashMap::new();
                local.insert(template.clone(), TypeRef::Named(concrete.clone()));
                for (param, arg) in param_names.iter().zip(args.iter()) {
                    local.insert(param.to_ascii_lowercase(), arg.clone());
                }
                substitute_routine(&mut routine, &local);
                routine.owner = Some(concrete.clone());
                routine.generic = Vec::new();
                pass.routine(&mut routine);
                routines.push(routine);
            }
        }
        while let Some((template, concrete, args)) = pass.pending_routines.pop() {
            let Some(mut routine) = pass.routine_templates.get(&template).cloned() else {
                continue;
            };
            let local: HashMap<String, TypeRef> = routine
                .generic
                .iter()
                .map(|param| param.to_ascii_lowercase())
                .zip(args.iter().cloned())
                .collect();
            substitute_routine(&mut routine, &local);
            routine.name = concrete;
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
    let instantiated_routines: HashSet<String> = pass
        .routine_instances
        .keys()
        .filter_map(|key| key.split_once('<').map(|(name, _)| name.to_string()))
        .collect();
    program.routines.retain(|routine| {
        if let Some(owner) = routine.owner.as_deref() {
            let is_tmpl = !routine.generic.is_empty()
                || is_template_method(routine, &pass.templates, &concrete_classes);
            return !is_tmpl || !instantiated.contains(&owner.to_ascii_lowercase());
        }
        routine.generic.is_empty()
            || !instantiated_routines.contains(&routine.name.to_ascii_lowercase())
    });
    for routine in &program.routines {
        if !routine.generic.is_empty()
            || is_template_method(routine, &pass.templates, &concrete_classes)
        {
            pass.leftover.get_or_insert(routine.line);
        }
    }
    program.routines.extend(routines);
    pass.leftover
}
