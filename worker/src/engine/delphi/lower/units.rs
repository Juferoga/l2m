use super::*;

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

impl Scope {
    fn exported(lower: &Lower<'_>, ast: &ast::Program) -> Self {
        let mut values = selected(&lower.globals, &ast.public_values);
        values.extend(selected(&lower.globals, &ast.interface));
        Self {
            values,
            types: selected(&lower.types, &ast.public_types),
            classes: selected(&lower.class_keys, &ast.public_types),
            lows: selected(&lower.type_lows, &ast.public_types),
        }
    }

    fn import(&self, lower: &mut Lower<'_>) {
        lower.globals.extend(self.values.clone());
        lower.types.extend(self.types.clone());
        lower.class_keys.extend(self.classes.clone());
        lower.type_lows.extend(self.lows.clone());
    }
}

pub(crate) fn lower_linked(
    sources: &[&ast::Program],
    root: &ast::Program,
    budget: &Budget,
    env: &Env,
) -> Result<(Program, Vec<Tracker>), EngineError> {
    let mut lower = Lower::new(budget, root, None, env.display);
    let mut exports = HashMap::<String, Scope>::new();
    let mut trackers = Vec::new();
    let mut initialization = Vec::new();
    for ast in sources {
        lower.globals.clear();
        lower.types.clear();
        lower.class_keys.clear();
        lower.type_lows.clear();
        lower.opaque.clear();
        lower.opaque_noted.clear();
        lower.date = Default::default();
        lower.snippet = ast.name.is_none();
        for (unit, line) in &ast.uses {
            if let Some(scope) = exports.get(&unit.to_ascii_lowercase()) {
                scope.import(&mut lower);
                lower.tracker.translated(Rule::DelphiUnit, *line);
            } else {
                lower.import_unit(unit, *line, env);
            }
        }
        if let Some(routine) = lower.source(ast)? {
            initialization.push(Stmt::Call {
                routine,
                args: Vec::new(),
            });
        }
        if ast.unit {
            exports.insert(
                ast.name.as_ref().expect("unit name").to_ascii_lowercase(),
                Scope::exported(&lower, ast),
            );
        }
        trackers.push(std::mem::take(&mut lower.tracker));
    }
    initialization.append(&mut lower.program.entry);
    lower.program.entry = initialization;
    Ok((lower.program, trackers))
}
