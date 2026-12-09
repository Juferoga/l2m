use std::collections::{BTreeSet, HashMap, HashSet};

use super::topo_order;
use crate::engine::delphi::ast::{self, Decl, TypeDef};
use crate::engine::delphi::mentions::Mentions;

pub(super) struct Facts {
    pub unit: bool,
    pub interface_uses: Vec<usize>,
    pub implementation_uses: Vec<usize>,
    pub mentions: HashSet<String>,
    pub provides: HashSet<String>,
}

pub(super) struct Group {
    pub members: Vec<usize>,
    pub initialization: Vec<usize>,
    pub root: usize,
}

pub(super) struct Plan {
    pub singles: Vec<usize>,
    pub groups: Vec<Group>,
}

fn shares_objects(decl: &Decl) -> bool {
    matches!(
        decl,
        Decl::Type {
            def: TypeDef::Class(_) | TypeDef::Structured(_),
            ..
        }
    )
}

fn declared_objects(ast: &ast::Program) -> impl Iterator<Item = String> + '_ {
    ast.decls[..ast.interface_decls]
        .iter()
        .filter(|decl| shares_objects(decl))
        .filter_map(|decl| match decl {
            Decl::Type { name, .. } => Some(name.to_ascii_lowercase()),
            _ => None,
        })
}

fn mentions_any(mentions: &Mentions, names: &HashSet<String>) -> bool {
    mentions.names.iter().any(|name| names.contains(name))
}

fn provided(ast: &ast::Program, objects: &HashSet<String>) -> HashSet<String> {
    let mut out: HashSet<String> = declared_objects(ast).collect();
    for decl in &ast.decls[..ast.interface_decls] {
        if let Decl::Var { names, ty, .. } = decl {
            let mut seen = Mentions::default();
            seen.ty(ty);
            if mentions_any(&seen, objects) {
                out.extend(names.iter().map(|name| name.to_ascii_lowercase()));
            }
        }
    }
    for routine in &ast.routines {
        let key = routine.name.to_ascii_lowercase();
        if routine.qualified || !ast.interface.contains(&key) {
            continue;
        }
        let mut seen = Mentions::default();
        seen.params(&routine.params);
        if let Some(ty) = &routine.returns {
            seen.ty(ty);
        }
        if mentions_any(&seen, objects) {
            out.insert(key);
        }
    }
    out
}

fn resolve(list: &[(String, usize)], units: &HashMap<String, usize>, own: usize) -> Vec<usize> {
    let mut out = Vec::new();
    for (name, _) in list {
        if let Some(&index) = units.get(&name.to_ascii_lowercase())
            && index != own
            && !out.contains(&index)
        {
            out.push(index);
        }
    }
    out
}

pub(super) fn facts(asts: &[&ast::Program], units: &HashMap<String, usize>) -> Vec<Facts> {
    let objects: HashSet<String> = asts
        .iter()
        .filter(|ast| ast.unit)
        .flat_map(|ast| declared_objects(ast))
        .collect();
    asts.iter()
        .enumerate()
        .map(|(index, ast)| {
            let mut seen = Mentions::default();
            seen.program(ast);
            Facts {
                unit: ast.unit,
                interface_uses: resolve(&ast.uses, units, index),
                implementation_uses: resolve(&ast.implementation_uses, units, index),
                mentions: seen.names,
                provides: if ast.unit {
                    provided(ast, &objects)
                } else {
                    HashSet::new()
                },
            }
        })
        .collect()
}

struct Sets {
    parent: Vec<usize>,
    size: Vec<usize>,
}

impl Sets {
    fn new(count: usize) -> Self {
        Self {
            parent: (0..count).collect(),
            size: vec![1; count],
        }
    }

    fn find(&mut self, node: usize) -> usize {
        let mut top = node;
        while self.parent[top] != top {
            top = self.parent[top];
        }
        let mut current = node;
        while self.parent[current] != top {
            current = std::mem::replace(&mut self.parent[current], top);
        }
        top
    }

    fn join(&mut self, left: usize, right: usize) -> bool {
        let (left, right) = (self.find(left), self.find(right));
        if left == right {
            return false;
        }
        self.parent[right] = left;
        self.size[left] += self.size[right];
        true
    }

    fn weight(&mut self, node: usize) -> usize {
        let top = self.find(node);
        self.size[top]
    }
}

fn closure(root: usize, edges: &[Vec<usize>]) -> Vec<usize> {
    let mut seen = vec![false; edges.len()];
    let mut pending = vec![root];
    let mut out = Vec::new();
    while let Some(node) = pending.pop() {
        if std::mem::replace(&mut seen[node], true) {
            continue;
        }
        out.push(node);
        pending.extend(edges[node].iter().copied());
    }
    out.sort_unstable();
    out
}

fn cycles(members: &[usize], edges: &[Vec<usize>], inside: &[bool]) -> Vec<Vec<usize>> {
    let count = edges.len();
    let mut order = vec![usize::MAX; count];
    let mut low = vec![0; count];
    let mut open = vec![false; count];
    let mut stack = Vec::new();
    let mut next = 0;
    let mut found = Vec::new();
    for &start in members {
        if order[start] != usize::MAX {
            continue;
        }
        let mut work = vec![(start, 0usize)];
        order[start] = next;
        low[start] = next;
        next += 1;
        stack.push(start);
        open[start] = true;
        while let Some(&(node, cursor)) = work.last() {
            let target = edges[node].get(cursor).copied();
            if let Some(last) = work.last_mut() {
                last.1 += 1;
            }
            match target {
                Some(child) if !inside[child] => {}
                Some(child) if order[child] == usize::MAX => {
                    order[child] = next;
                    low[child] = next;
                    next += 1;
                    stack.push(child);
                    open[child] = true;
                    work.push((child, 0));
                }
                Some(child) => {
                    if open[child] {
                        low[node] = low[node].min(order[child]);
                    }
                }
                None => {
                    work.pop();
                    if let Some(&(parent, _)) = work.last() {
                        low[parent] = low[parent].min(low[node]);
                    }
                    if low[node] == order[node] {
                        let mut component = Vec::new();
                        while let Some(top) = stack.pop() {
                            open[top] = false;
                            component.push(top);
                            if top == node {
                                break;
                            }
                        }
                        if component.len() > 1 {
                            found.push(component);
                        }
                    }
                }
            }
        }
    }
    found
}

fn components(members: &[usize], facts: &[Facts], edges: &[Vec<usize>]) -> Vec<Vec<usize>> {
    let count = facts.len();
    let mut inside = vec![false; count];
    for &member in members {
        inside[member] = true;
    }
    let mut sets = Sets::new(count);
    for &user in members {
        for &used in &edges[user] {
            if inside[used]
                && facts[user]
                    .mentions
                    .iter()
                    .any(|name| facts[used].provides.contains(name))
            {
                sets.join(user, used);
            }
        }
    }
    for cycle in cycles(members, edges, &inside) {
        for &node in &cycle[1..] {
            sets.join(cycle[0], node);
        }
    }
    let mut changed = true;
    while changed {
        changed = false;
        for &user in members {
            for &used in &edges[user] {
                if inside[used] && sets.weight(used) > 1 {
                    changed |= sets.join(used, user);
                }
            }
        }
    }
    let mut by_set: HashMap<usize, Vec<usize>> = HashMap::new();
    for &member in members {
        by_set.entry(sets.find(member)).or_default().push(member);
    }
    let mut out: Vec<Vec<usize>> = by_set.into_values().collect();
    out.sort();
    out
}

fn startup(root: usize, members: &[usize], edges: &[Vec<usize>]) -> Vec<usize> {
    let allowed: HashSet<usize> = members.iter().copied().collect();
    let mut done = HashSet::new();
    let mut out = Vec::new();
    for start in std::iter::once(root).chain(members.iter().copied()) {
        if !done.insert(start) {
            continue;
        }
        let mut work = vec![(start, 0usize)];
        while let Some(&(node, cursor)) = work.last() {
            if let Some(last) = work.last_mut() {
                last.1 += 1;
            }
            match edges[node].get(cursor) {
                Some(&child) if allowed.contains(&child) && done.insert(child) => {
                    work.push((child, 0));
                }
                Some(_) => {}
                None => {
                    out.push(node);
                    work.pop();
                }
            }
        }
    }
    out
}

fn group(members: Vec<usize>, facts: &[Facts], edges: &[Vec<usize>]) -> Group {
    let local: HashMap<usize, usize> = members
        .iter()
        .enumerate()
        .map(|(position, &node)| (node, position))
        .collect();
    let deps: Vec<BTreeSet<usize>> = members
        .iter()
        .map(|&node| {
            facts[node]
                .interface_uses
                .iter()
                .filter_map(|used| local.get(used).copied())
                .collect()
        })
        .collect();
    let ordered: Vec<usize> = topo_order(members.len(), &deps)
        .into_iter()
        .map(|position| members[position])
        .collect();
    let root = ordered
        .iter()
        .copied()
        .find(|&node| !facts[node].unit)
        .unwrap_or(*ordered.last().expect("group members"));
    let position: HashMap<usize, usize> = ordered
        .iter()
        .enumerate()
        .map(|(position, &node)| (node, position))
        .collect();
    let initialization = startup(root, &ordered, edges)
        .into_iter()
        .map(|node| position[&node])
        .collect();
    Group {
        members: ordered,
        initialization,
        root,
    }
}

pub(super) fn plan(facts: &[Facts]) -> Plan {
    let count = facts.len();
    let edges: Vec<Vec<usize>> = facts
        .iter()
        .map(|item| {
            let mut all = item.interface_uses.clone();
            for used in &item.implementation_uses {
                if !all.contains(used) {
                    all.push(*used);
                }
            }
            all
        })
        .collect();
    let mut used = vec![false; count];
    for list in &edges {
        for &node in list {
            used[node] = true;
        }
    }
    let mut roots: Vec<usize> = (0..count)
        .filter(|&node| !facts[node].unit || !used[node])
        .collect();
    let mut covered = vec![false; count];
    let mut seen = BTreeSet::new();
    let mut single = BTreeSet::new();
    let mut groups = Vec::new();
    let mut next = 0;
    loop {
        if next == roots.len() {
            let Some(left) = (0..count).find(|&node| !covered[node]) else {
                break;
            };
            roots.push(left);
        }
        let members = closure(roots[next], &edges);
        next += 1;
        for &member in &members {
            covered[member] = true;
        }
        for component in components(&members, facts, &edges) {
            if component.len() == 1 {
                single.insert(component[0]);
            } else if seen.insert(component.clone()) {
                groups.push(group(component, facts, &edges));
            }
        }
    }
    let deps: Vec<BTreeSet<usize>> = edges
        .iter()
        .map(|list| list.iter().copied().collect())
        .collect();
    let singles = topo_order(count, &deps)
        .into_iter()
        .filter(|node| single.contains(node))
        .collect();
    Plan { singles, groups }
}
