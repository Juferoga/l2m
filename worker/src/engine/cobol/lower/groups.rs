use super::*;

const MAX_GROUP_SLOTS: usize = 1024;

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
pub(super) struct DisplayField {
    picture: Picture,
    leading: bool,
    separate: bool,
}

impl DisplayField {
    fn width(self) -> u32 {
        self.picture.digits + self.picture.scale + u32::from(self.separate)
    }

    pub(super) fn display(self, text: Expr) -> Expr {
        if self.separate && !self.leading {
            let width = self.width() - 1 + u32::from(self.picture.scale > 0);
            concat(slice(text.clone(), 1, width), slice(text, 0, 1))
        } else {
            text
        }
    }

    fn encode(self, value: Expr) -> Expr {
        let mut picture = self.picture;
        picture.signed &= !self.separate;
        let digits = Expr::Builtin(Builtin::RecordDigits(picture), vec![value.clone()]);
        if self.separate {
            let sign = Expr::Builtin(Builtin::Picture(self.picture), vec![value]);
            let sign = slice(sign, 0, 1);
            if self.leading {
                concat(sign, digits)
            } else {
                concat(digits, sign)
            }
        } else if self.leading && self.width() > 1 {
            Expr::Builtin(Builtin::GroupOverpunch(true), vec![digits])
        } else {
            digits
        }
    }

    fn initial_text(self, value: Option<&Literal>) -> String {
        let value = value
            .and_then(|value| literal_value(value, &Type::Decimal(self.picture.scale)))
            .and_then(|value| literal_text(&value))
            .filter(|value| looks_numeric(value))
            .unwrap_or_default();
        let value = value.trim();
        let unsigned = value.trim_start_matches(['-', '+']);
        let (whole, fraction) = unsigned.split_once('.').unwrap_or((unsigned, ""));
        let (digits, scale) = (self.picture.digits as usize, self.picture.scale as usize);
        let mut text = "0".repeat(digits.saturating_sub(whole.len()));
        text.push_str(&whole[whole.len().saturating_sub(digits)..]);
        text.extend(fraction.chars().take(scale));
        text.extend(std::iter::repeat_n(
            '0',
            scale.saturating_sub(fraction.len()),
        ));
        let negative =
            self.picture.signed && value.starts_with('-') && text.contains(|ch| ch != '0');
        let sign_at = if self.leading { 0 } else { text.len() };
        if self.separate {
            text.insert(sign_at, if negative { '-' } else { '+' });
        } else if negative {
            let at = sign_at.min(text.len() - 1);
            let digit = text.as_bytes()[at];
            text.replace_range(at..at + 1, &char::from(digit - b'0' + b'p').to_string());
        }
        text
    }
}

struct Slot {
    place: Place,
    width: u32,
    numeric: Option<DisplayField>,
}

enum Receiver {
    Group(Vec<Slot>),
    Field(Place, Option<DisplayField>),
}

fn slice(text: Expr, offset: u32, width: u32) -> Expr {
    Expr::Builtin(
        Builtin::RecordSlice,
        vec![
            text,
            Expr::Int(i64::from(offset) + 1),
            Expr::Int(i64::from(width)),
        ],
    )
}

fn concat(left: Expr, right: Expr) -> Expr {
    Expr::binary(BinOp::Add, left, right)
}

fn join(parts: &mut [Expr]) -> Expr {
    match parts {
        [] => Expr::Str(String::new()),
        [part] => std::mem::replace(part, Expr::Str(String::new())),
        parts => {
            let (left, right) = parts.split_at_mut(parts.len() / 2);
            concat(join(left), join(right))
        }
    }
}

fn compare(op: BinOp, left: Expr, right: Expr) -> Expr {
    Expr::binary(
        op,
        Expr::Builtin(Builtin::GroupCompare, vec![left, right]),
        Expr::Int(0),
    )
}

fn repeated(value: &str, width: u32) -> Expr {
    Expr::Str(value.chars().cycle().take(width as usize).collect())
}

fn literal_position(expr: &ast::Expr) -> Option<u32> {
    match expr {
        ast::Expr::Lit(Literal::Num(text)) => text.parse().ok(),
        _ => None,
    }
}

fn figurative(expr: &ast::Expr) -> Option<&str> {
    match expr {
        ast::Expr::Lit(Literal::All(text)) => Some(text),
        ast::Expr::Lit(Literal::Fig(fig)) => match fig {
            Fig::Space => Some(" "),
            Fig::Zero => Some("0"),
            Fig::Quote => Some("\""),
            Fig::LowValue | Fig::Null => Some("\0"),
            Fig::HighValue => None,
        },
        _ => None,
    }
}

impl Lower<'_> {
    pub(super) fn is_group(&self, reference: &ast::Ref) -> bool {
        if reference.qualifiers.is_empty() {
            matches!(self.syms.get(&reference.name), Some(Sym::Group))
        } else {
            self.group_positions(reference).next().is_some()
        }
    }

    pub(super) fn is_group_operand(&self, expr: &ast::Expr) -> bool {
        matches!(expr, ast::Expr::Ref(reference) if self.is_group(reference))
    }

    fn display_field(&self, position: usize) -> Option<DisplayField> {
        let mut item = &self.data_items[position];
        if !matches!(item.usage.as_deref(), None | Some("DISPLAY")) {
            return None;
        }
        let Pic::Numeric(picture) = self
            .item_fields
            .get(&position)
            .and_then(|var| self.pictures.get(var).copied())
            .or_else(|| picture_info(item))?
        else {
            return None;
        };
        if picture.digits + picture.scale == 0 {
            return None;
        }
        if item.sign.is_none()
            && let Some(parent) = self
                .group_parents(position)
                .find(|parent| parent.sign.is_some())
        {
            item = parent;
        }
        Some(DisplayField {
            picture,
            leading: picture.signed && item.sign.is_some_and(|sign| sign.leading),
            separate: picture.signed && item.sign.is_some_and(|sign| sign.separate),
        })
    }

    fn group_parents(&self, position: usize) -> impl Iterator<Item = &ast::DataItem> {
        let item = &self.data_items[position];
        let mut level = item.level;
        self.data_items[..position]
            .iter()
            .rev()
            .take_while(move |parent| {
                parent.section == item.section && !matches!(parent.level, 66 | 77 | 78)
            })
            .filter(move |parent| {
                if parent.level >= level {
                    return false;
                }
                level = parent.level;
                true
            })
    }

    fn group_positions<'a>(&'a self, reference: &'a ast::Ref) -> impl Iterator<Item = usize> + 'a {
        self.group_items
            .get(&reference.name)
            .into_iter()
            .flatten()
            .copied()
            .filter(|&position| {
                let mut names = self
                    .group_parents(position)
                    .filter_map(|parent| parent.name.as_ref());
                reference
                    .qualifiers
                    .iter()
                    .all(|qualifier| names.any(|name| name == qualifier))
            })
    }

    pub(super) fn display_field_for(&self, var: VarId) -> Option<DisplayField> {
        self.field_items
            .get(&var)
            .and_then(|&position| self.display_field(position))
    }

    fn group_end(&self, start: usize) -> usize {
        let group = &self.data_items[start];
        self.data_items[start + 1..]
            .iter()
            .take_while(|item| {
                item.section == group.section
                    && (item.level == 88 || item.level > group.level && item.level <= 49)
            })
            .count()
            + start
            + 1
    }

    fn group_slots(&mut self, reference: &ast::Ref) -> R<Vec<Slot>> {
        let start = {
            let mut positions = self.group_positions(reference);
            match (positions.next(), positions.next()) {
                (Some(position), None) => position,
                _ => {
                    return skip(
                        Code::CobolUnknown,
                        format!("La referencia al grupo {} no es única", reference.name),
                    );
                }
            }
        };
        if std::iter::once(&self.data_items[start])
            .chain(self.group_parents(start))
            .any(|item| item.depending || !matches!(item.usage.as_deref(), None | Some("DISPLAY")))
        {
            return skip(
                Code::CobolUnknown,
                format!(
                    "{} tiene una disposición de grupo no soportada",
                    reference.name
                ),
            );
        }
        let index = self.subscript(reference, self.item_occurs.contains_key(&start))?;
        let end = self.group_end(start);
        let mut slots = Vec::new();
        self.group_parts(start + 1, end, index.as_deref(), &mut slots)?;
        if slots.is_empty() {
            return skip(
                Code::CobolUnknown,
                format!("{} no tiene posiciones DISPLAY", reference.name),
            );
        }
        Ok(slots)
    }

    fn group_parts(
        &mut self,
        mut position: usize,
        end: usize,
        index: Option<&Expr>,
        slots: &mut Vec<Slot>,
    ) -> R<()> {
        while position < end {
            self.budget.tick()?;
            let item = &self.data_items[position];
            if item.level == 88 {
                position += 1;
                continue;
            }
            let label = item.name.as_deref().unwrap_or("FILLER");
            if item.redefines.is_some() {
                position = self.group_end(position).min(end);
                continue;
            }
            if item.depending
                || !matches!(item.usage.as_deref(), None | Some("DISPLAY"))
                || index.is_some() && item.occurs.is_some()
            {
                return skip(
                    Code::CobolUnknown,
                    format!("{label} tiene una disposición de grupo no soportada"),
                );
            }
            let count = item.occurs;
            if count.is_some_and(|count| count as usize > MAX_GROUP_SLOTS) {
                return skip(
                    Code::CobolOccurs,
                    "El grupo tiene demasiadas posiciones OCCURS",
                );
            }
            let next = self.group_end(position).min(end);
            if next > position + 1 && item.picture.is_none() {
                for occurrence in 0..count.unwrap_or(1) {
                    let own = count.map(|_| Expr::Int(i64::from(occurrence)));
                    self.group_parts(position + 1, next, own.as_ref().or(index), slots)?;
                }
                position = next;
                continue;
            }
            let numeric = self.display_field(position);
            let Some(width) =
                numeric
                    .map(DisplayField::width)
                    .or_else(|| match picture_info(item) {
                        Some(Pic::Alpha(width)) => Some(width),
                        _ => item
                            .picture
                            .as_deref()
                            .and_then(edit_mask)
                            .and_then(|_| display_size(item)),
                    })
            else {
                return skip(
                    Code::CobolUnknown,
                    format!("{label} no tiene una PIC DISPLAY de grupo soportada"),
                );
            };
            if slots.len() + count.unwrap_or(1) as usize > MAX_GROUP_SLOTS {
                return skip(
                    Code::CobolOccurs,
                    "El grupo tiene demasiados campos DISPLAY",
                );
            }
            let (var, numeric) = if item.name.is_none() {
                (self.group_filler(position, width, numeric), None)
            } else if let Some(&var) = self.item_fields.get(&position) {
                (var, numeric)
            } else {
                return skip(
                    Code::CobolUnknown,
                    format!("{label} no tiene almacenamiento traducido"),
                );
            };
            let array = matches!(self.program.var(var).ty, Type::Array(..));
            if array != (count.is_some() || index.is_some()) {
                return skip(
                    Code::CobolOccurs,
                    "El grupo tiene una disposición OCCURS no soportada",
                );
            }
            for occurrence in 0..count.unwrap_or(1) {
                self.budget.tick()?;
                let index = count
                    .map(|_| Expr::Int(i64::from(occurrence)))
                    .or_else(|| index.cloned());
                slots.push(Slot {
                    place: Place {
                        var,
                        index: index.map(Box::new),
                    },
                    width,
                    numeric,
                });
            }
            position += 1;
        }
        Ok(())
    }

    fn group_filler(
        &mut self,
        position: usize,
        width: u32,
        numeric: Option<DisplayField>,
    ) -> VarId {
        if let Some(&var) = self.group_fillers.get(&position) {
            return var;
        }
        let item = &self.data_items[position];
        let ty = Type::Str;
        let init = match (numeric, &item.value) {
            (Some(field), value) => Expr::Str(field.initial_text(value.as_ref())),
            (None, Some(Literal::All(text))) => repeated(text, width),
            (None, Some(Literal::Fig(Fig::Zero))) => repeated("0", width),
            (None, Some(Literal::Fig(Fig::Quote))) => repeated("\"", width),
            (None, Some(Literal::Fig(Fig::LowValue | Fig::Null))) => repeated("\0", width),
            (None, value) => {
                let text = value
                    .as_ref()
                    .and_then(|value| literal_value(value, &ty))
                    .and_then(|value| literal_text(&value))
                    .unwrap_or_default();
                Expr::Str(fit_text(&text, width))
            }
        };
        let var = self.program.add_var(Var {
            display: "GRUPO-FILLER".into(),
            ty: self.item_occurs.get(&position).map_or(Type::Str, |count| {
                Type::Array(Box::new(Type::Str), *count as usize)
            }),
            kind: VarKind::Global,
            init: Some(init),
            line: item.line,
        });
        self.program.globals.push(var);
        self.group_fillers.insert(position, var);
        var
    }

    fn raw_place(&mut self, place: &Place) -> Place {
        let var = *self.group_raw.entry(place.var).or_insert_with(|| {
            let field = self.program.var(place.var);
            let ty = match field.ty {
                Type::Array(_, count) => Type::Array(Box::new(Type::Str), count),
                _ => Type::Str,
            };
            let var = self.program.add_var(Var {
                display: format!("{}-TEXTO", field.display),
                ty,
                kind: VarKind::Global,
                init: None,
                line: field.line,
            });
            self.program.globals.push(var);
            var
        });
        Place {
            var,
            index: place.index.clone(),
        }
    }

    fn group_text(&mut self, slots: &[Slot]) -> Expr {
        let mut parts: Vec<_> = slots
            .iter()
            .map(|slot| {
                let value = slot.place.as_expr();
                match slot.numeric {
                    Some(field) => Expr::Builtin(
                        Builtin::GroupRaw,
                        vec![self.raw_place(&slot.place).as_expr(), field.encode(value)],
                    ),
                    None => Expr::Builtin(Builtin::Pad(slot.width), vec![value]),
                }
            })
            .collect();
        join(&mut parts)
    }

    fn group_value(&mut self, reference: &ast::Ref) -> R<(Expr, Option<u32>)> {
        let whole = ast::Ref {
            refmod: false,
            slice: None,
            ..reference.clone()
        };
        let slots = self.group_slots(&whole)?;
        let width: u32 = slots.iter().map(|slot| slot.width).sum();
        let text = self.group_text(&slots);
        match &reference.slice {
            Some(bounds) => {
                let length = match &bounds.1 {
                    Some(length) => literal_position(length).filter(|&length| length <= width),
                    None => literal_position(&bounds.0)
                        .filter(|&start| (1..=width).contains(&start))
                        .map(|start| width - start + 1),
                };
                Ok((self.slice(text, bounds)?, length))
            }
            None => Ok((text, Some(width))),
        }
    }

    pub(super) fn comparison_operand(&mut self, expr: &ast::Expr) -> R<Expr> {
        if let ast::Expr::Ref(reference) = expr
            && self.is_group(reference)
        {
            return self.group_value(reference).map(|(value, _)| value);
        }
        self.group_scalar(expr, false)
    }

    pub(super) fn compare_group(
        &mut self,
        op: BinOp,
        left: &ast::Expr,
        right: &ast::Expr,
    ) -> R<Expr> {
        if let ast::Expr::Ref(reference) = left
            && self.is_group(reference)
        {
            let (left, width) = self.group_value(reference)?;
            let right = self.group_comparison_value(right, width)?;
            return Ok(compare(op, left, right));
        }
        let ast::Expr::Ref(reference) = right else {
            return skip(Code::CobolUnknown, "La comparación requiere un grupo");
        };
        let (right, width) = self.group_value(reference)?;
        let left = self.group_comparison_value(left, width)?;
        Ok(compare(op, left, right))
    }

    fn group_comparison_value(&mut self, expr: &ast::Expr, width: Option<u32>) -> R<Expr> {
        match (figurative(expr), width) {
            (Some(" "), _) => Ok(Expr::Str(String::new())),
            (Some(pattern), Some(width)) => Ok(repeated(pattern, width)),
            (Some(_), None) => skip(
                Code::CobolUnknown,
                "La comparación de grupo con una figurativa requiere una longitud fija",
            ),
            (None, _) => self.comparison_operand(expr),
        }
    }

    pub(super) fn evaluate_group_comparison(
        &mut self,
        op: BinOp,
        left: &ast::Expr,
        right: &ast::Expr,
    ) -> R<Expr> {
        if self.is_group_operand(left) || self.is_group_operand(right) {
            self.compare_group(op, left, right)
        } else {
            let left = self.comparison_operand(left)?;
            let right = self.comparison_operand(right)?;
            Ok(compare(op, left, right))
        }
    }

    pub(super) fn group_operand(&mut self, expr: &ast::Expr) -> R<Expr> {
        if let ast::Expr::Ref(reference) = expr
            && self.is_group(reference)
        {
            return self.group_value(reference).map(|(value, _)| value);
        }
        self.group_scalar(expr, true)
    }

    fn group_scalar(&mut self, expr: &ast::Expr, storage: bool) -> R<Expr> {
        let value = self.expr(expr, Ctx::Value)?;
        if value.ty(&self.program) == Type::Str {
            return Ok(value);
        }
        if let Some(var) = field_of(&value)
            && let Some(Pic::Numeric(picture)) = self.pictures.get(&var).copied()
        {
            if storage && let Some(field) = self.display_field_for(var) {
                let index = match &value {
                    Expr::Index(_, index) => Some(index.clone()),
                    _ => None,
                };
                let raw = self.raw_place(&Place { var, index });
                return Ok(Expr::Builtin(
                    Builtin::GroupRaw,
                    vec![raw.as_expr(), field.encode(value)],
                ));
            }
            let field = DisplayField {
                picture: Picture {
                    signed: false,
                    ..picture
                },
                leading: false,
                separate: false,
            };
            return Ok(field.encode(value));
        }
        if let ast::Expr::Lit(Literal::Num(text)) = expr {
            return Ok(Expr::Str(
                text.chars().filter(char::is_ascii_digit).collect(),
            ));
        }
        Ok(self.as_text(value))
    }

    pub(super) fn move_group(&mut self, from: &ast::Expr, to: &[ast::Ref]) -> R<Vec<Stmt>> {
        let source_group = self.is_group_operand(from);
        let mut receivers = Vec::new();
        for reference in to {
            if self.is_group(reference) {
                receivers.push(Receiver::Group(self.group_slots(reference)?));
            } else {
                let place = self.place(reference)?;
                let numeric = self.display_field_for(place.var);
                receivers.push(Receiver::Field(place, numeric));
            }
        }
        let mut out = Vec::new();
        let pattern = figurative(from);
        let source = match pattern {
            Some(_) => None,
            None => Some(self.group_operand(from)?),
        };
        let text = |width| match &source {
            Some(value) => Expr::Builtin(Builtin::Pad(width), vec![value.clone()]),
            None => repeated(pattern.unwrap_or_default(), width),
        };
        for receiver in receivers {
            match receiver {
                Receiver::Group(slots) => {
                    let width = slots.iter().map(|slot| slot.width).sum();
                    self.store_group(&mut out, slots, text(width));
                }
                Receiver::Field(place, Some(field)) if source_group => {
                    let buffer = self.temp("GRUPO-DESTINO", Type::Str);
                    out.push(self.assign(Place::scalar(buffer), text(field.width()), false));
                    self.store_group_number(&mut out, place, field, Expr::Var(buffer));
                }
                Receiver::Field(place, _) if source_group => {
                    if place.ty(&self.program) != Type::Str {
                        return skip(
                            Code::CobolUnknown,
                            "El destino de MOVE desde un grupo requiere USAGE DISPLAY",
                        );
                    }
                    let value = source.clone().expect("MOVE desde un grupo");
                    out.push(self.move_to(place, value));
                }
                Receiver::Field(place, _) => {
                    let value = self.expr(from, Ctx::Value)?;
                    out.push(self.move_to(place, value));
                }
            }
        }
        Ok(out)
    }

    fn store_group(&mut self, out: &mut Vec<Stmt>, slots: Vec<Slot>, text: Expr) {
        let mut offset = 0;
        let buffer = self.temp("GRUPO-DESTINO", Type::Str);
        out.push(self.assign(Place::scalar(buffer), text, false));
        for slot in slots {
            let value = slice(Expr::Var(buffer), offset, slot.width);
            offset += slot.width;
            match slot.numeric {
                Some(field) => self.store_group_number(out, slot.place, field, value),
                None => out.push(self.assign(slot.place, value, false)),
            }
        }
    }

    pub(super) fn initialize_groups(&mut self) -> Result<(), EngineError> {
        let mut entry = Vec::new();
        let mut initialized_until = 0;
        for position in 0..self.data_items.len() {
            let item = &self.data_items[position];
            if position < initialized_until
                || !(1..=49).contains(&item.level)
                || !matches!(item.section, ast::Section::Working | ast::Section::Local)
                || item.picture.is_some()
                || item.redefines.is_some()
            {
                continue;
            }
            let Some(value) = item.value.clone() else {
                continue;
            };
            let end = self.group_end(position);
            if end == position + 1 {
                continue;
            }
            self.line = item.line;
            let value = ast::Expr::Lit(value);
            match self.group_initializers(position, end, &value) {
                Ok(stmts) => {
                    entry.extend(stmts);
                    initialized_until = end;
                }
                Err(Fail::Engine(error)) => return Err(error),
                Err(Fail::Skip(code, reason)) => self.tracker.warn(code, self.line, reason),
            }
        }
        entry.append(&mut self.program.entry);
        self.program.entry = entry;
        Ok(())
    }

    fn group_initializers(&mut self, start: usize, end: usize, value: &ast::Expr) -> R<Vec<Stmt>> {
        let count = self.item_occurs.get(&start).copied();
        if count.is_some_and(|count| count as usize > MAX_GROUP_SLOTS) {
            return skip(
                Code::CobolOccurs,
                "VALUE de grupo con demasiadas posiciones OCCURS",
            );
        }
        let mut out = Vec::new();
        let mut used_slots = 0;
        for occurrence in 0..count.unwrap_or(1) {
            let index = count.map(|_| Expr::Int(i64::from(occurrence)));
            let mut slots = Vec::new();
            self.group_parts(start + 1, end, index.as_ref(), &mut slots)?;
            used_slots += slots.len();
            if used_slots > MAX_GROUP_SLOTS {
                return skip(
                    Code::CobolOccurs,
                    "VALUE de grupo con demasiados campos DISPLAY",
                );
            }
            let width = slots.iter().map(|slot| slot.width).sum();
            let text = match figurative(value) {
                Some(pattern) => repeated(pattern, width),
                None => Expr::Builtin(Builtin::Pad(width), vec![self.group_operand(value)?]),
            };
            self.store_group(&mut out, slots, text);
        }
        Ok(out)
    }

    fn store_group_number(
        &mut self,
        out: &mut Vec<Stmt>,
        place: Place,
        field: DisplayField,
        raw: Expr,
    ) {
        let shadow = self.raw_place(&place);
        let value = if field.separate {
            let decoder = self.group_decoder(field);
            Expr::Call(decoder, vec![raw.clone()])
        } else {
            let raw = if field.leading && field.width() > 1 {
                Expr::Builtin(Builtin::GroupOverpunch(false), vec![raw.clone()])
            } else {
                raw.clone()
            };
            Expr::Builtin(Builtin::RecordNum(field.picture), vec![raw])
        };
        out.push(self.assign(place, value, false));
        out.push(self.assign(shadow, raw, false));
    }

    fn group_decoder(&mut self, field: DisplayField) -> RoutineId {
        if let Some(&routine) = self.group_decoders.get(&field) {
            return routine;
        }
        let text = self.program.add_var(Var {
            display: "TEXTO".into(),
            ty: Type::Str,
            kind: VarKind::Param,
            init: None,
            line: self.line,
        });
        let width = field.width() - 1;
        let sign_at = if field.leading { 0 } else { width };
        let digits_at = u32::from(field.leading);
        let sign = slice(Expr::Var(text), sign_at, 1);
        let digits = slice(Expr::Var(text), digits_at, width);
        let value = Expr::Builtin(Builtin::RecordNum(field.picture), vec![digits]);
        let routine = RoutineId(self.program.routines.len());
        self.program.routines.push(Routine {
            display: "GRUPO-NUMERO".into(),
            params: vec![text],
            locals: Vec::new(),
            returns: Some(Type::Decimal(field.picture.scale)),
            result: None,
            body: vec![
                Stmt::If {
                    cond: Expr::binary(BinOp::Eq, sign, Expr::Str("-".into())),
                    then_body: vec![Stmt::Return(Some(Expr::Unary(
                        UnOp::Neg,
                        Box::new(value.clone()),
                    )))],
                    else_body: Vec::new(),
                },
                Stmt::Return(Some(value)),
            ],
            public: false,
            ends_program: false,
            line: self.line,
        });
        self.group_decoders.insert(field, routine);
        routine
    }

    pub(super) fn sync_group_storage(&mut self) {
        if self.group_raw.is_empty() {
            return;
        }
        sync_writes(&mut self.program.entry, &self.group_raw);
        for routine in &mut self.program.routines {
            sync_writes(&mut routine.body, &self.group_raw);
        }
    }
}

fn sync_writes(body: &mut Vec<Stmt>, shadow: &HashMap<VarId, VarId>) {
    let clear = |place: &Place| {
        shadow.get(&place.var).map(|&var| Stmt::Assign {
            place: Place {
                var,
                index: place.index.clone(),
            },
            value: Expr::Str(String::new()),
            round: Round::Truncate,
        })
    };
    for mut stmt in std::mem::take(body) {
        for child in stmt.children_mut() {
            sync_writes(child, shadow);
        }
        match &mut stmt {
            Stmt::Assign { place, .. } => {
                let reset = clear(place);
                body.extend(reset);
                body.push(stmt);
            }
            Stmt::For {
                var,
                body: loop_body,
                ..
            } => {
                let reset = clear(&Place::scalar(*var));
                if let Some(reset) = reset.clone() {
                    loop_body.insert(0, reset);
                }
                body.extend(reset);
                body.push(stmt);
            }
            _ => body.push(stmt),
        }
    }
}
