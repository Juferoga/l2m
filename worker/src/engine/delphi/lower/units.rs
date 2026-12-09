use super::*;

#[derive(Clone, Default)]
struct Names {
    globals: HashMap<String, Sym>,
    types: HashMap<String, TypeResult>,
    class_keys: HashMap<String, ClassId>,
    type_lows: HashMap<String, i64>,
    opaque: HashMap<String, String>,
    opaque_noted: HashSet<String>,
}

struct Slot {
    names: Names,
    tracker: Tracker,
    method_calls: Vec<(RoutineId, String, usize)>,
    snippet: bool,
    declared: Vec<Option<RoutineId>>,
    initializer: Option<RoutineId>,
}

#[derive(Clone, Copy)]
enum Pass {
    Interface,
    Implementation,
    Bodies,
}

#[derive(Default)]
struct Scope {
    values: HashMap<String, Sym>,
    types: HashMap<String, TypeResult>,
    classes: HashMap<String, ClassId>,
    lows: HashMap<String, i64>,
}

fn selected<T: Clone>(map: &HashMap<String, T>, names: &[String]) -> HashMap<String, T> {
    names
        .iter()
        .filter_map(|key| Some((key.clone(), map.get(key)?.clone())))
        .collect()
}

fn merge<T: Clone>(target: &mut HashMap<String, T>, source: &HashMap<String, T>, replace: bool) {
    for (key, value) in source {
        if replace {
            target.insert(key.clone(), value.clone());
        } else {
            target.entry(key.clone()).or_insert_with(|| value.clone());
        }
    }
}

impl Scope {
    fn exported(lower: &Lower<'_>, ast: &ast::Program) -> Self {
        let mut values = selected(&lower.globals, &ast.public_values);
        values.extend(selected(&lower.globals, &ast.interface));
        let mut types = selected(&lower.types, &ast.public_types);
        types.retain(|_, resolved| resolved.is_ok());
        Self {
            values,
            types,
            classes: selected(&lower.class_keys, &ast.public_types),
            lows: selected(&lower.type_lows, &ast.public_types),
        }
    }

    fn import(&self, lower: &mut Lower<'_>, replace: bool) {
        merge(&mut lower.globals, &self.values, replace);
        merge(&mut lower.types, &self.types, replace);
        merge(&mut lower.class_keys, &self.classes, replace);
        merge(&mut lower.type_lows, &self.lows, replace);
    }
}

impl Lower<'_> {
    fn take_names(&mut self) -> Names {
        Names {
            globals: std::mem::take(&mut self.globals),
            types: std::mem::take(&mut self.types),
            class_keys: std::mem::take(&mut self.class_keys),
            type_lows: std::mem::take(&mut self.type_lows),
            opaque: std::mem::take(&mut self.opaque),
            opaque_noted: std::mem::take(&mut self.opaque_noted),
        }
    }

    fn swap_unit(&mut self, slot: &mut Slot) {
        std::mem::swap(&mut self.globals, &mut slot.names.globals);
        std::mem::swap(&mut self.types, &mut slot.names.types);
        std::mem::swap(&mut self.class_keys, &mut slot.names.class_keys);
        std::mem::swap(&mut self.type_lows, &mut slot.names.type_lows);
        std::mem::swap(&mut self.opaque, &mut slot.names.opaque);
        std::mem::swap(&mut self.opaque_noted, &mut slot.names.opaque_noted);
        std::mem::swap(&mut self.tracker, &mut slot.tracker);
        std::mem::swap(&mut self.method_calls, &mut slot.method_calls);
        std::mem::swap(&mut self.snippet, &mut slot.snippet);
    }

    fn within<T>(
        &mut self,
        slot: &mut Slot,
        work: impl FnOnce(&mut Self, &mut Slot) -> Result<T, EngineError>,
    ) -> Result<T, EngineError> {
        self.swap_unit(slot);
        let outcome = work(self, slot);
        self.swap_unit(slot);
        outcome
    }

    fn use_scopes(
        &mut self,
        uses: &[(String, usize)],
        exports: &HashMap<String, Scope>,
        env: &Env,
        pass: Pass,
    ) {
        let first = !matches!(pass, Pass::Bodies);
        let replace = matches!(pass, Pass::Interface);
        for (unit, line) in uses {
            if let Some(scope) = exports.get(&unit.to_ascii_lowercase()) {
                scope.import(self, replace);
                if first {
                    self.tracker.translated(Rule::DelphiUnit, *line);
                }
            } else if first {
                self.import_unit(unit, *line, env);
            }
        }
    }
}

fn remember(exports: &mut HashMap<String, Scope>, ast: &ast::Program, scope: Scope) {
    if ast.unit {
        exports.insert(
            ast.name.as_ref().expect("unit name").to_ascii_lowercase(),
            scope,
        );
    }
}

pub(crate) fn lower_linked(
    sources: &[&ast::Program],
    initialization: &[usize],
    root: &ast::Program,
    budget: &Budget,
    env: &Env,
) -> Result<(Program, Vec<Tracker>), EngineError> {
    let mut lower = Lower::new(budget, root, None, env.display);
    lower.synthesize_exceptions(sources);
    let shared = lower.take_names();
    let mut slots: Vec<Slot> = sources
        .iter()
        .map(|ast| Slot {
            names: shared.clone(),
            tracker: Tracker::default(),
            method_calls: Vec::new(),
            snippet: ast.name.is_none(),
            declared: Vec::new(),
            initializer: None,
        })
        .collect();
    let mut exports = HashMap::<String, Scope>::new();
    for (ast, slot) in sources.iter().zip(&mut slots) {
        let scope = lower.within(slot, |lower, _| {
            lower.use_scopes(&ast.uses, &exports, env, Pass::Interface);
            lower.interface_part(ast)?;
            Ok(Scope::exported(lower, ast))
        })?;
        remember(&mut exports, ast, scope);
    }
    for (ast, slot) in sources.iter().zip(&mut slots) {
        let scope = lower.within(slot, |lower, slot| {
            lower.use_scopes(
                &ast.implementation_uses,
                &exports,
                env,
                Pass::Implementation,
            );
            slot.declared = lower.implementation_part(ast)?;
            Ok(Scope::exported(lower, ast))
        })?;
        remember(&mut exports, ast, scope);
    }
    for (ast, slot) in sources.iter().zip(&mut slots) {
        lower.within(slot, |lower, slot| {
            lower.use_scopes(&ast.uses, &exports, env, Pass::Bodies);
            lower.use_scopes(&ast.implementation_uses, &exports, env, Pass::Bodies);
            let declared = std::mem::take(&mut slot.declared);
            slot.initializer = lower.bodies(ast, declared)?;
            Ok(())
        })?;
    }
    for slot in &mut slots {
        lower.within(slot, |lower, _| {
            lower.flush_method_calls();
            Ok(())
        })?;
    }
    let mut calls: Vec<Stmt> = initialization
        .iter()
        .filter_map(|&position| slots[position].initializer)
        .map(|routine| Stmt::Call {
            routine,
            args: Vec::new(),
        })
        .collect();
    calls.append(&mut lower.program.entry);
    lower.program.entry = calls;
    let trackers = slots.into_iter().map(|slot| slot.tracker).collect();
    Ok((lower.program, trackers))
}
