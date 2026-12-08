use std::collections::{HashMap, HashSet, VecDeque};

use super::{Lower, R, skip, terminal};
use crate::engine::EngineError;
use crate::engine::cobol::ast::{self, GoToTarget, StmtKind};
use crate::engine::ir::{
    Arm, BinOp, Expr, Label, Place, Routine, RoutineId, Stmt, Type, Var, VarKind,
};
use crate::engine::names;
use crate::engine::rules::{Code, Rule};

#[derive(Clone, Copy)]
pub(super) enum StateSource {
    Leading,
    SectionBody(usize),
    Unit(usize),
}

pub(super) struct SectionPlan {
    pub(super) name: Option<String>,
    pub(super) section_unit: Option<usize>,
    pub(super) members: Vec<usize>,
    pub(super) includes_leading: bool,
    pub(super) unit_names: HashMap<String, usize>,
    pub(super) use_state_machine: bool,
    pub(super) states: Vec<StateSource>,
    pub(super) state_routines: Vec<RoutineId>,
    pub(super) label_to_state: HashMap<String, usize>,
    pub(super) unit_to_state: HashMap<usize, usize>,
    pub(super) dispatcher: Option<RoutineId>,
    pub(super) parameterized: bool,
    pub(super) performed_states: HashSet<usize>,
    pub(super) line: usize,
}

pub(super) struct FlowContext {
    pub(super) section_name: Option<String>,
    pub(super) labels: HashMap<String, usize>,
    pub(super) halt_exits_section: bool,
}

fn target_in_section(
    targets: &[GoToTarget],
    depending: bool,
    section_name: Option<&str>,
    names: &HashMap<String, usize>,
) -> Option<usize> {
    if depending || targets.len() != 1 {
        return None;
    }
    let target = &targets[0];
    if let Some(qualifier) = target.section.as_deref()
        && section_name != Some(qualifier)
    {
        return None;
    }
    names.get(&target.name).copied()
}

fn collect_goto_targets(
    stmts: &[ast::Stmt],
    section_name: Option<&str>,
    labels: &HashMap<String, usize>,
    out: &mut Vec<usize>,
) {
    for stmt in stmts {
        if let StmtKind::GoTo { targets, depending } = &stmt.kind
            && let Some(target) = target_in_section(targets, *depending, section_name, labels)
        {
            out.push(target);
        }
        for nested in stmt.nested() {
            collect_goto_targets(nested, section_name, labels, out);
        }
    }
}

fn has_intra_goto(
    stmts: &[ast::Stmt],
    section_name: Option<&str>,
    unit_names: &HashMap<String, usize>,
) -> bool {
    let mut found = Vec::new();
    collect_goto_targets(stmts, section_name, unit_names, &mut found);
    !found.is_empty()
}

fn state_stmts(ast: &ast::Program, source: StateSource) -> &[ast::Stmt] {
    match source {
        StateSource::Leading => &ast.leading,
        StateSource::SectionBody(pos) | StateSource::Unit(pos) => &ast.units[pos].body,
    }
}

fn resolve_unit(
    name: &str,
    preferred_section: Option<usize>,
    sections: &[SectionPlan],
    global_units: &HashMap<String, usize>,
) -> Option<usize> {
    if let Some(sec_idx) = preferred_section
        && let Some(&pos) = sections[sec_idx].unit_names.get(name)
    {
        return Some(pos);
    }
    global_units.get(name).copied()
}

fn plan_sections(
    ast: &ast::Program,
    global_units: &HashMap<String, usize>,
) -> (Vec<SectionPlan>, Vec<usize>, HashSet<usize>) {
    let mut sections: Vec<SectionPlan> = Vec::new();
    let mut unit_section = vec![0usize; ast.units.len()];
    let first_explicit = ast
        .units
        .iter()
        .position(|unit| unit.section)
        .unwrap_or(ast.units.len());
    if first_explicit > 0 {
        let mut unit_names = HashMap::new();
        let mut members = Vec::with_capacity(first_explicit);
        let sec_idx = sections.len();
        for pos in 0..first_explicit {
            members.push(pos);
            unit_section[pos] = sec_idx;
            unit_names.entry(ast.units[pos].name.clone()).or_insert(pos);
        }
        sections.push(SectionPlan {
            name: None,
            section_unit: None,
            members,
            includes_leading: false,
            unit_names,
            use_state_machine: false,
            states: Vec::new(),
            state_routines: Vec::new(),
            label_to_state: HashMap::new(),
            unit_to_state: HashMap::new(),
            dispatcher: None,
            parameterized: false,
            performed_states: HashSet::new(),
            line: ast.units[0].line,
        });
    }
    let mut pos = first_explicit;
    while pos < ast.units.len() {
        let sec_idx = sections.len();
        let section_pos = pos;
        let mut unit_names = HashMap::new();
        unit_section[section_pos] = sec_idx;
        unit_names.insert(ast.units[section_pos].name.clone(), section_pos);
        let mut members = Vec::new();
        pos += 1;
        while pos < ast.units.len() && !ast.units[pos].section {
            members.push(pos);
            unit_section[pos] = sec_idx;
            unit_names.entry(ast.units[pos].name.clone()).or_insert(pos);
            pos += 1;
        }
        sections.push(SectionPlan {
            name: Some(ast.units[section_pos].name.clone()),
            section_unit: Some(section_pos),
            members,
            includes_leading: false,
            unit_names,
            use_state_machine: false,
            states: Vec::new(),
            state_routines: Vec::new(),
            label_to_state: HashMap::new(),
            unit_to_state: HashMap::new(),
            dispatcher: None,
            parameterized: false,
            performed_states: HashSet::new(),
            line: ast.units[section_pos].line,
        });
    }
    for sec in &mut sections {
        let sec_name = sec.name.as_deref();
        if sec.section_unit.is_none()
            && !ast.leading.is_empty()
            && has_intra_goto(&ast.leading, None, &sec.unit_names)
        {
            sec.includes_leading = true;
            sec.use_state_machine = true;
        }
        if let Some(section_pos) = sec.section_unit
            && has_intra_goto(&ast.units[section_pos].body, sec_name, &sec.unit_names)
        {
            sec.use_state_machine = true;
        }
        for &member in &sec.members {
            if has_intra_goto(&ast.units[member].body, sec_name, &sec.unit_names) {
                sec.use_state_machine = true;
            }
        }
        if !sec.use_state_machine {
            continue;
        }
        if sec.includes_leading {
            sec.states.push(StateSource::Leading);
        }
        if let Some(section_pos) = sec.section_unit {
            if !ast.units[section_pos].body.is_empty() || sec.members.is_empty() {
                let idx = sec.states.len();
                sec.states.push(StateSource::SectionBody(section_pos));
                sec.unit_to_state.insert(section_pos, idx);
                sec.label_to_state
                    .insert(ast.units[section_pos].name.clone(), idx);
            } else {
                sec.unit_to_state.insert(section_pos, 0);
                sec.label_to_state
                    .insert(ast.units[section_pos].name.clone(), 0);
            }
        }
        for &member in &sec.members {
            let idx = sec.states.len();
            sec.states.push(StateSource::Unit(member));
            sec.unit_to_state.insert(member, idx);
            sec.label_to_state
                .entry(ast.units[member].name.clone())
                .or_insert(idx);
        }
    }
    let mut performed_units = HashSet::new();
    let mut perform_ranges: Vec<(usize, usize)> = Vec::new();
    let implicit_sec = sections
        .first()
        .filter(|sec| sec.section_unit.is_none())
        .map(|_| 0usize);
    let mut stack: Vec<(&ast::Stmt, Option<usize>)> = ast
        .leading
        .iter()
        .map(|stmt| (stmt, implicit_sec))
        .collect();
    for (unit_pos, unit) in ast.units.iter().enumerate() {
        let sec_idx = Some(unit_section[unit_pos]);
        stack.extend(unit.body.iter().map(|stmt| (stmt, sec_idx)));
    }
    while let Some((stmt, caller_sec)) = stack.pop() {
        if let StmtKind::Perform {
            target: Some((first, last)),
            ..
        } = &stmt.kind
        {
            let start = resolve_unit(first, caller_sec, &sections, global_units);
            let start_sec = start.map(|pos| unit_section[pos]);
            let end = last
                .as_ref()
                .and_then(|last| {
                    resolve_unit(last, start_sec.or(caller_sec), &sections, global_units)
                })
                .or(start);
            if let (Some(start), Some(end)) = (start, end) {
                let end = end.max(start);
                for index in start..=end {
                    performed_units.insert(index);
                }
                perform_ranges.push((start, end));
            }
        }
        for nested in stmt.nested() {
            stack.extend(nested.iter().map(|inner| (inner, caller_sec)));
        }
    }
    for (start, end) in perform_ranges {
        let mut index = start;
        while index <= end {
            let sec_idx = unit_section[index];
            let sec = &mut sections[sec_idx];
            if !sec.use_state_machine {
                index += 1;
                continue;
            }
            let slice_start = index;
            while index < end && unit_section[index + 1] == sec_idx {
                index += 1;
            }
            let slice_end = index;
            index += 1;
            let (local_start, local_end) = section_state_range(sec, slice_start, slice_end);
            let last_state = sec.states.len().saturating_sub(1);
            if local_start != 0 || local_end != last_state {
                sec.parameterized = true;
            }
            mark_performed_states(ast, sec, local_start, local_end);
        }
    }
    (sections, unit_section, performed_units)
}

fn section_state_range(sec: &SectionPlan, start: usize, end: usize) -> (usize, usize) {
    let last_state = sec.states.len().saturating_sub(1);
    let local_start = sec.unit_to_state.get(&start).copied().unwrap_or(0);
    let local_end = if Some(end) == sec.section_unit {
        last_state
    } else {
        sec.unit_to_state.get(&end).copied().unwrap_or(last_state)
    };
    (local_start, local_end.max(local_start))
}

fn mark_performed_states(
    ast: &ast::Program,
    sec: &mut SectionPlan,
    local_start: usize,
    local_end: usize,
) {
    let mut queue = VecDeque::new();
    let mut visited = HashSet::new();
    queue.push_back(local_start);
    visited.insert(local_start);
    let sec_name = sec.name.as_deref();
    while let Some(state_idx) = queue.pop_front() {
        sec.performed_states.insert(state_idx);
        let stmts = state_stmts(ast, sec.states[state_idx]);
        let mut targets = Vec::new();
        collect_goto_targets(stmts, sec_name, &sec.label_to_state, &mut targets);
        for target in targets {
            if visited.insert(target) {
                queue.push_back(target);
            }
        }
        if state_idx != local_end
            && state_idx + 1 < sec.states.len()
            && !terminal(stmts)
            && visited.insert(state_idx + 1)
        {
            queue.push_back(state_idx + 1);
        }
    }
}

fn definitely_returns(stmts: &[Stmt]) -> bool {
    for stmt in stmts {
        let returns = match stmt {
            Stmt::Return(_) | Stmt::Fail(_) => true,
            Stmt::If {
                then_body,
                else_body,
                ..
            } => {
                !else_body.is_empty()
                    && definitely_returns(then_body)
                    && definitely_returns(else_body)
            }
            Stmt::Switch { arms, default, .. } => {
                default
                    .as_ref()
                    .is_some_and(|body| !body.is_empty() && definitely_returns(body))
                    && arms.iter().all(|arm| definitely_returns(&arm.body))
            }
            _ => false,
        };
        if returns {
            return true;
        }
    }
    false
}

fn definitely_exits(stmts: &[Stmt]) -> bool {
    for stmt in stmts {
        let exits = match stmt {
            Stmt::Return(_) | Stmt::Fail(_) | Stmt::Break | Stmt::Continue => true,
            Stmt::If {
                then_body,
                else_body,
                ..
            } => {
                !else_body.is_empty() && definitely_exits(then_body) && definitely_exits(else_body)
            }
            Stmt::Switch { arms, default, .. } => {
                default
                    .as_ref()
                    .is_some_and(|body| !body.is_empty() && definitely_exits(body))
                    && arms.iter().all(|arm| definitely_exits(&arm.body))
            }
            _ => false,
        };
        if exits {
            return true;
        }
    }
    false
}

fn trim_unreachable(stmts: &mut Vec<Stmt>) {
    let mut cut = false;
    let mut kept = Vec::with_capacity(stmts.len());
    for mut stmt in std::mem::take(stmts) {
        if cut {
            if matches!(stmt, Stmt::Todo(_) | Stmt::TodoAt(..)) {
                kept.push(stmt);
            }
            continue;
        }
        for child in stmt.children_mut() {
            trim_unreachable(child);
        }
        let exits = definitely_exits(std::slice::from_ref(&stmt));
        kept.push(stmt);
        if exits {
            cut = true;
        }
    }
    *stmts = kept;
}

impl Lower<'_> {
    pub(super) fn lower_procedure(&mut self, ast: &ast::Program) -> Result<(), EngineError> {
        for (position, unit) in ast.units.iter().enumerate() {
            let id = RoutineId(self.program.routines.len());
            self.program.routines.push(Routine {
                display: names::strip_sequence(&unit.name),
                params: Vec::new(),
                locals: Vec::new(),
                returns: None,
                result: None,
                body: Vec::new(),
                public: false,
                ends_program: false,
                line: unit.line,
            });
            self.routines.push(id);
            self.units.entry(unit.name.clone()).or_insert(position);
            self.tracker.apply(Rule::CobolParagraph, unit.line);
        }
        let (mut sections, unit_section, performed_units) = plan_sections(ast, &self.units);
        for sec in &mut sections {
            if !sec.use_state_machine {
                continue;
            }
            let dispatcher = match sec.section_unit {
                Some(section_pos) => self.routines[section_pos],
                None => {
                    let id = RoutineId(self.program.routines.len());
                    self.program.routines.push(Routine {
                        display: "FLUJO".to_string(),
                        params: Vec::new(),
                        locals: Vec::new(),
                        returns: None,
                        result: None,
                        body: Vec::new(),
                        public: false,
                        ends_program: false,
                        line: sec.line,
                    });
                    id
                }
            };
            sec.dispatcher = Some(dispatcher);
            for &source in &sec.states {
                let routine = match source {
                    StateSource::Leading => {
                        let id = RoutineId(self.program.routines.len());
                        self.program.routines.push(Routine {
                            display: "INICIO".to_string(),
                            params: Vec::new(),
                            locals: Vec::new(),
                            returns: Some(Type::Int),
                            result: None,
                            body: Vec::new(),
                            public: false,
                            ends_program: false,
                            line: ast.leading.first().map_or(sec.line, |stmt| stmt.line),
                        });
                        id
                    }
                    StateSource::SectionBody(section_pos) => {
                        let id = RoutineId(self.program.routines.len());
                        self.program.routines.push(Routine {
                            display: format!(
                                "{}-INICIO",
                                names::strip_sequence(&ast.units[section_pos].name)
                            ),
                            params: Vec::new(),
                            locals: Vec::new(),
                            returns: Some(Type::Int),
                            result: None,
                            body: Vec::new(),
                            public: false,
                            ends_program: false,
                            line: ast.units[section_pos].line,
                        });
                        id
                    }
                    StateSource::Unit(pos) => {
                        let id = self.routines[pos];
                        self.program.routines[id.0].returns = Some(Type::Int);
                        id
                    }
                };
                sec.state_routines.push(routine);
            }
        }
        self.sections = sections;
        self.unit_section = unit_section;
        let section_count = self.sections.len();
        let mut unit_terminal = vec![false; ast.units.len()];
        for sec_idx in 0..section_count {
            self.current_section = Some(sec_idx);
            if !self.sections[sec_idx].use_state_machine {
                let section_unit = self.sections[sec_idx].section_unit;
                let members = self.sections[sec_idx].members.clone();
                if let Some(section_pos) = section_unit {
                    let mut body = self.block(&ast.units[section_pos].body)?;
                    unit_terminal[section_pos] = terminal(&ast.units[section_pos].body);
                    for &member in &members {
                        let member_body = self.block(&ast.units[member].body)?;
                        unit_terminal[member] = terminal(&ast.units[member].body);
                        self.program.routines[self.routines[member].0].body = member_body;
                    }
                    if !unit_terminal[section_pos] {
                        for &member in &members {
                            body.push(Stmt::Call {
                                routine: self.routines[member],
                                args: Vec::new(),
                            });
                            if unit_terminal[member] {
                                unit_terminal[section_pos] = true;
                                break;
                            }
                        }
                    }
                    self.program.routines[self.routines[section_pos].0].body = body;
                } else {
                    for &member in &members {
                        let body = self.block(&ast.units[member].body)?;
                        unit_terminal[member] = terminal(&ast.units[member].body);
                        self.program.routines[self.routines[member].0].body = body;
                    }
                }
                continue;
            }
            let is_last_in_entry = sec_idx + 1 == section_count;
            let states = self.sections[sec_idx].states.clone();
            let state_routines = self.sections[sec_idx].state_routines.clone();
            let sec_name = self.sections[sec_idx].name.clone();
            let labels = self.sections[sec_idx].label_to_state.clone();
            let performed_states = self.sections[sec_idx].performed_states.clone();
            for (state_idx, source) in states.iter().copied().enumerate() {
                self.flow = Some(FlowContext {
                    section_name: sec_name.clone(),
                    labels: labels.clone(),
                    halt_exits_section: is_last_in_entry && !performed_states.contains(&state_idx),
                });
                let mut body = self.block(state_stmts(ast, source))?;
                self.flow = None;
                trim_unreachable(&mut body);
                if !definitely_returns(&body) {
                    body.push(Stmt::Return(Some(Expr::Int(-1))));
                }
                self.program.routines[state_routines[state_idx].0].body = body;
            }
            let dispatcher = self.sections[sec_idx].dispatcher.unwrap();
            let parameterized = self.sections[sec_idx].parameterized;
            let line = self.sections[sec_idx].line;
            self.build_dispatcher(dispatcher, &state_routines, parameterized, line);
        }
        let implicit_sec = self
            .sections
            .first()
            .filter(|sec| sec.section_unit.is_none())
            .map(|_| 0usize);
        self.current_section = implicit_sec;
        let leading_in_machine = self
            .sections
            .first()
            .is_some_and(|sec| sec.includes_leading);
        let mut entry = if leading_in_machine {
            Vec::new()
        } else {
            self.block(&ast.leading)?
        };
        if leading_in_machine || !terminal(&ast.leading) {
            for sec_idx in 0..section_count {
                if self.sections[sec_idx].use_state_machine {
                    let dispatcher = self.sections[sec_idx].dispatcher.unwrap();
                    let args = if self.sections[sec_idx].parameterized {
                        let last_state = self.sections[sec_idx].states.len().saturating_sub(1);
                        vec![Expr::Int(0), Expr::Int(last_state as i64)]
                    } else {
                        Vec::new()
                    };
                    entry.push(Stmt::Call {
                        routine: dispatcher,
                        args,
                    });
                } else if let Some(section_pos) = self.sections[sec_idx].section_unit {
                    entry.push(Stmt::Call {
                        routine: self.routines[section_pos],
                        args: Vec::new(),
                    });
                    if unit_terminal[section_pos] {
                        if !performed_units.contains(&section_pos)
                            && terminal(&ast.units[section_pos].body)
                        {
                            self.program.routines[self.routines[section_pos].0].ends_program = true;
                        }
                        break;
                    }
                } else {
                    let mut stopped = false;
                    for pos in self.sections[sec_idx].members.clone() {
                        entry.push(Stmt::Call {
                            routine: self.routines[pos],
                            args: Vec::new(),
                        });
                        if unit_terminal[pos] {
                            if !performed_units.contains(&pos) && terminal(&ast.units[pos].body) {
                                self.program.routines[self.routines[pos].0].ends_program = true;
                            }
                            stopped = true;
                            break;
                        }
                    }
                    if stopped {
                        break;
                    }
                }
            }
        }
        self.current_section = None;
        self.program.entry = entry;
        Ok(())
    }

    fn build_dispatcher(
        &mut self,
        dispatcher: RoutineId,
        state_routines: &[RoutineId],
        parameterized: bool,
        line: usize,
    ) {
        let mut params = Vec::new();
        let mut locals = Vec::new();
        let mut body = Vec::new();
        let fin = if parameterized {
            let start_var = self.program.add_var(Var {
                display: "INICIO".to_string(),
                ty: Type::Int,
                kind: VarKind::Param,
                init: None,
                line,
            });
            let end_var = self.program.add_var(Var {
                display: "FIN".to_string(),
                ty: Type::Int,
                kind: VarKind::Param,
                init: None,
                line,
            });
            params.push(start_var);
            params.push(end_var);
            let actual = self.program.add_var(Var {
                display: "ACTUAL".to_string(),
                ty: Type::Int,
                kind: VarKind::Local,
                init: None,
                line,
            });
            locals.push(actual);
            body.push(Stmt::Assign {
                place: Place::scalar(actual),
                value: Expr::Var(start_var),
                round: crate::engine::ir::Round::Truncate,
            });
            Some((actual, end_var))
        } else {
            let actual = self.program.add_var(Var {
                display: "ACTUAL".to_string(),
                ty: Type::Int,
                kind: VarKind::Local,
                init: Some(Expr::Int(0)),
                line,
            });
            locals.push(actual);
            Some((actual, actual))
        };
        let (actual, end_var) = fin.unwrap();
        let siguiente = self.program.add_var(Var {
            display: "SIGUIENTE".to_string(),
            ty: Type::Int,
            kind: VarKind::Local,
            init: None,
            line,
        });
        locals.push(siguiente);
        let arms: Vec<Arm> = state_routines
            .iter()
            .enumerate()
            .map(|(index, &routine)| Arm {
                labels: vec![Label::Value(Expr::Int(index as i64))],
                body: vec![Stmt::Assign {
                    place: Place::scalar(siguiente),
                    value: Expr::Call(routine, Vec::new()),
                    round: crate::engine::ir::Round::Truncate,
                }],
            })
            .collect();
        let last_state = state_routines.len().saturating_sub(1) as i64;
        let advance = if state_routines.len() <= 1 {
            vec![Stmt::Return(None)]
        } else {
            let at_end = if parameterized {
                Expr::binary(
                    BinOp::Or,
                    Expr::binary(BinOp::Eq, Expr::Var(actual), Expr::Var(end_var)),
                    Expr::binary(BinOp::Ge, Expr::Var(actual), Expr::Int(last_state)),
                )
            } else {
                Expr::binary(BinOp::Ge, Expr::Var(actual), Expr::Int(last_state))
            };
            vec![Stmt::If {
                cond: at_end,
                then_body: vec![Stmt::Return(None)],
                else_body: vec![Stmt::Assign {
                    place: Place::scalar(actual),
                    value: Expr::binary(BinOp::Add, Expr::Var(actual), Expr::Int(1)),
                    round: crate::engine::ir::Round::Truncate,
                }],
            }]
        };
        let step = Stmt::If {
            cond: Expr::binary(BinOp::Eq, Expr::Var(siguiente), Expr::Int(-2)),
            then_body: vec![Stmt::Return(None)],
            else_body: vec![Stmt::If {
                cond: Expr::binary(BinOp::Ge, Expr::Var(siguiente), Expr::Int(0)),
                then_body: vec![Stmt::Assign {
                    place: Place::scalar(actual),
                    value: Expr::Var(siguiente),
                    round: crate::engine::ir::Round::Truncate,
                }],
                else_body: advance,
            }],
        };
        body.push(Stmt::While {
            cond: Expr::binary(BinOp::Ge, Expr::Var(actual), Expr::Int(0)),
            body: vec![
                Stmt::Assign {
                    place: Place::scalar(siguiente),
                    value: Expr::Int(-1),
                    round: crate::engine::ir::Round::Truncate,
                },
                Stmt::Switch {
                    subject: Some(Expr::Var(actual)),
                    arms,
                    default: None,
                },
                step,
            ],
        });
        let routine = &mut self.program.routines[dispatcher.0];
        routine.params = params;
        routine.locals = locals;
        routine.body = body;
    }

    pub(super) fn go_to(
        &mut self,
        line: usize,
        targets: &[GoToTarget],
        depending: bool,
    ) -> R<Vec<Stmt>> {
        if depending {
            return skip(
                Code::CobolGoto,
                "GO TO DEPENDING ON no se traduce; el código generado sigue de largo con la instrucción siguiente",
            );
        }
        if targets.len() != 1 {
            return skip(
                Code::CobolGoto,
                "GO TO no se tradujo porque no tiene un único párrafo destino; el código generado sigue de largo con la instrucción siguiente",
            );
        }
        if let Some(ctx) = &self.flow
            && let Some(state_idx) =
                target_in_section(targets, false, ctx.section_name.as_deref(), &ctx.labels)
        {
            self.tracker.translated(Rule::CobolParagraph, line);
            return Ok(vec![Stmt::Return(Some(Expr::Int(state_idx as i64)))]);
        }
        skip(
            Code::CobolGoto,
            "GO TO no se tradujo porque salta fuera de la sección actual o a un párrafo inexistente; el código generado sigue de largo con la instrucción siguiente",
        )
    }

    pub(super) fn calls_flow(&self, first: &str, last: Option<&String>) -> R<Vec<Stmt>> {
        let Some(start) = resolve_unit(first, self.current_section, &self.sections, &self.units)
        else {
            return skip(
                Code::CobolUnknown,
                format!("El párrafo {first} no existe en el código recibido"),
            );
        };
        let start_sec = self.unit_section.get(start).copied();
        let end = match last {
            Some(last) => match resolve_unit(
                last,
                start_sec.or(self.current_section),
                &self.sections,
                &self.units,
            ) {
                Some(end) if end >= start => end,
                _ => {
                    return skip(
                        Code::CobolUnknown,
                        format!("El rango {first} THRU {last} no es válido"),
                    );
                }
            },
            None => start,
        };
        let mut out = Vec::new();
        let mut index = start;
        while index <= end {
            let sec_idx = self.unit_section[index];
            let sec = &self.sections[sec_idx];
            if sec.use_state_machine {
                let slice_start = index;
                while index < end && self.unit_section[index + 1] == sec_idx {
                    index += 1;
                }
                let slice_end = index;
                index += 1;
                let (local_start, local_end) = section_state_range(sec, slice_start, slice_end);
                let args = if sec.parameterized {
                    vec![Expr::Int(local_start as i64), Expr::Int(local_end as i64)]
                } else {
                    Vec::new()
                };
                out.push(Stmt::Call {
                    routine: sec.dispatcher.unwrap(),
                    args,
                });
            } else {
                out.push(Stmt::Call {
                    routine: self.routines[index],
                    args: Vec::new(),
                });
                index += 1;
            }
        }
        Ok(out)
    }
}
