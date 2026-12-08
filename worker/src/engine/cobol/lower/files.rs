use super::picture::{Pic, expand_picture, picture_length};
use super::{Ctx, Lower, R, Sym, skip};
use crate::engine::cobol::ast::{self, Advance, Assign, OpenMode, StmtKind};
use crate::engine::ir::{
    BinOp, Builtin, Expr, FileFormat, FileMode, Picture, Place, Stmt, Type, Var, VarId, VarKind,
};
use crate::engine::rules::{Code, Rule};

#[derive(Debug, Clone)]
enum Slot {
    Alpha(Place, u32),
    Numeric(Place, Picture, u32),
    Filler(u32),
}

impl Slot {
    fn width(&self) -> u32 {
        match self {
            Slot::Alpha(_, width) | Slot::Numeric(_, _, width) | Slot::Filler(width) => *width,
        }
    }
}

#[derive(Debug, Clone)]
pub(super) struct Layout {
    slots: Vec<Slot>,
    width: u32,
}

#[derive(Debug, Clone)]
pub(super) struct FileInfo {
    path: Expr,
    format: FileFormat,
    optional: bool,
    strict: bool,
    status: VarId,
    sync: Vec<Stmt>,
    records: Vec<(String, Layout)>,
    width: u32,
}

#[derive(Debug, Clone)]
pub(super) enum FileEntry {
    Ready(Box<FileInfo>),
    Broken(String),
}

fn storage_width(picture: &str) -> u32 {
    expand_picture(picture)
        .iter()
        .filter(|symbol| !matches!(symbol, 'S' | 'V' | 'P'))
        .count() as u32
}

fn has_word(text: &str, word: &str) -> bool {
    text.split(|ch: char| !(ch.is_ascii_alphanumeric() || ch == '-'))
        .any(|token| token.eq_ignore_ascii_case(word))
}

impl Lower<'_> {
    pub(super) fn files_setup(&mut self, ast: &ast::Program) {
        if ast.files.is_empty() && ast.selects.is_empty() {
            return;
        }
        for fd in &ast.files {
            if fd.name.is_empty() {
                continue;
            }
            for record in &fd.records {
                self.record_files.insert(record.clone(), fd.name.clone());
            }
            let select = ast.selects.iter().find(|select| select.name == fd.name);
            let entry = match self.file_info(fd, select) {
                Ok(info) => {
                    self.tracker.translated(Rule::CobolFile, fd.line);
                    if let Some(select) = select {
                        self.tracker.translated(Rule::CobolFile, select.line);
                        if !select.ignored.is_empty() {
                            self.tracker.warn(
                                Code::CobolFileIo,
                                select.line,
                                format!(
                                    "SELECT {}: se ignoraron las cláusulas {}",
                                    select.name,
                                    select.ignored.join(" ")
                                ),
                            );
                        }
                    }
                    FileEntry::Ready(Box::new(info))
                }
                Err(reason) => {
                    self.tracker.untranslated(
                        Code::CobolFileIo,
                        fd.line,
                        format!("El archivo {} no se traduce: {reason}", fd.name),
                        1,
                    );
                    self.note(Code::CobolFileIo, fd.line, &fd.text);
                    FileEntry::Broken(reason)
                }
            };
            self.files.insert(fd.name.clone(), entry);
        }
        for select in &ast.selects {
            if self.files.contains_key(&select.name) {
                continue;
            }
            let reason = "no tiene descripción de archivo (FD)".to_string();
            self.tracker.untranslated(
                Code::CobolFileIo,
                select.line,
                format!("El archivo {} no se traduce: {reason}", select.name),
                1,
            );
            self.note(Code::CobolFileIo, select.line, &select.text);
            self.files
                .insert(select.name.clone(), FileEntry::Broken(reason));
        }
    }

    fn file_info(
        &mut self,
        fd: &ast::FileDesc,
        select: Option<&ast::FileSelect>,
    ) -> Result<FileInfo, String> {
        let Some(select) = select else {
            return Err("no tiene SELECT en FILE-CONTROL".into());
        };
        let fixed = match select.organization.as_deref() {
            Some("LINE SEQUENTIAL") => false,
            None | Some("SEQUENTIAL" | "RECORD SEQUENTIAL") => true,
            Some(organization) => {
                return Err(format!(
                    "ORGANIZATION {organization} no se traduce; solo LINE SEQUENTIAL y SEQUENTIAL"
                ));
            }
        };
        if let Some(access) = &select.access
            && access != "SEQUENTIAL"
        {
            return Err(format!(
                "ACCESS MODE IS {access} no se traduce; solo acceso secuencial"
            ));
        }
        if has_word(&fd.text, "LINAGE") {
            return Err("LINAGE no se traduce".into());
        }
        if has_word(&fd.text, "DEPENDING") {
            return Err("RECORD VARYING DEPENDING ON no se traduce".into());
        }
        let path = match &select.assign {
            Some(Assign::Literal(text)) => Expr::Str(text.clone()),
            Some(Assign::Name(name)) => match self.syms.get(name) {
                Some(Sym::Field { var, array: false })
                    if self.program.var(*var).ty == Type::Str =>
                {
                    Expr::Var(*var)
                }
                Some(_) => {
                    return Err(format!(
                        "ASSIGN TO {name} debe ser un campo alfanumérico sin OCCURS"
                    ));
                }
                None => Expr::Str(name.clone()),
            },
            Some(Assign::Device(device)) => {
                return Err(format!("ASSIGN TO {device} (dispositivo) no se traduce"));
            }
            None => return Err("el SELECT no tiene ASSIGN".into()),
        };
        if fd.records.is_empty() {
            return Err("el FD no tiene un registro de nivel 01".into());
        }
        let mut records = Vec::new();
        for name in &fd.records {
            let layout = self
                .layout(name)
                .map_err(|reason| format!("el registro {name} no se traduce: {reason}"))?;
            records.push((name.clone(), layout));
        }
        let width = records
            .iter()
            .map(|(_, layout)| layout.width)
            .max()
            .unwrap_or(0);
        if width == 0 {
            return Err("el registro no ocupa ninguna posición".into());
        }
        let format = if fixed {
            if let Some(mode) = &fd.recording_mode
                && mode != "F"
            {
                return Err(format!("RECORDING MODE {mode} no se traduce; solo F"));
            }
            match fd.record_size {
                Some(ast::RecordSize::Varying) => {
                    return Err("el archivo secuencial usa registros de longitud variable".into());
                }
                Some(ast::RecordSize::Fixed(length)) if length != width => {
                    return Err(format!(
                        "RECORD CONTAINS {length} no coincide con la longitud {width} del registro"
                    ));
                }
                _ => {}
            }
            if records.iter().any(|(_, layout)| layout.width != width) {
                return Err("el FD declara registros de distintas longitudes".into());
            }
            FileFormat::Fixed(width)
        } else {
            FileFormat::Lines
        };
        let (status, sync) = match &select.status {
            None => (self.hidden_status(&fd.name, select.line), Vec::new()),
            Some(name) => match self.syms.get(name) {
                Some(Sym::Field { var, array: false }) => {
                    let var = *var;
                    if self.program.var(var).ty == Type::Str {
                        (var, Vec::new())
                    } else if self.program.var(var).ty.is_integral() {
                        let hidden = self.hidden_status(&fd.name, select.line);
                        let sync = vec![self.assign(
                            Place::scalar(var),
                            Expr::Builtin(Builtin::ToInt, vec![Expr::Var(hidden)]),
                            false,
                        )];
                        (hidden, sync)
                    } else {
                        return Err(format!("FILE STATUS {name} debe ser PIC XX o 99"));
                    }
                }
                Some(Sym::Group) => {
                    let layout = self.layout(name)?;
                    if layout.width != 2 {
                        return Err(format!("FILE STATUS {name} debe ocupar dos posiciones"));
                    }
                    let hidden = self.hidden_status(&fd.name, select.line);
                    let sync = self.distribute(&layout, Expr::Var(hidden));
                    (hidden, sync)
                }
                Some(Sym::Broken { reason, .. }) => {
                    return Err(format!("FILE STATUS {name}: {reason}"));
                }
                _ => return Err(format!("FILE STATUS {name} no es un campo declarado")),
            },
        };
        Ok(FileInfo {
            path,
            format,
            optional: select.optional,
            strict: select.status.is_none(),
            status,
            sync,
            records,
            width,
        })
    }

    fn hidden_status(&mut self, file: &str, line: usize) -> VarId {
        let var = self.program.add_var(Var {
            display: format!("{file}-ESTADO"),
            ty: Type::Str,
            kind: VarKind::Global,
            init: Some(Expr::Str("00".into())),
            line,
        });
        self.program.globals.push(var);
        var
    }

    fn layout(&self, name: &str) -> Result<Layout, String> {
        let items = self.data_items;
        let Some(start) = items
            .iter()
            .position(|item| item.name.as_deref() == Some(name) && (1..=49).contains(&item.level))
        else {
            return Err(format!("{name} no está declarado"));
        };
        let base = items[start].level;
        let mut slots = Vec::new();
        let mut width = 0u32;
        for (position, item) in items.iter().enumerate().skip(start) {
            if position > start {
                if item.level == 88 {
                    continue;
                }
                if !(2..=49).contains(&item.level) || item.level <= base {
                    break;
                }
            }
            let display = item.name.clone().unwrap_or_else(|| "FILLER".into());
            if item.redefines.is_some() {
                return Err(format!("{display} usa REDEFINES"));
            }
            if item.occurs.is_some() {
                return Err(format!("{display} usa OCCURS"));
            }
            let group = items[position + 1..]
                .iter()
                .find(|next| next.level != 88)
                .is_some_and(|next| (2..=49).contains(&next.level) && next.level > item.level);
            if group {
                continue;
            }
            if let Some(usage) = item.usage.as_deref()
                && usage != "DISPLAY"
            {
                return Err(format!(
                    "{display} usa USAGE {usage}; solo se traducen campos DISPLAY"
                ));
            }
            if has_word(&item.text, "SIGN") || has_word(&item.text, "SEPARATE") {
                return Err(format!("{display} usa SIGN LEADING o SEPARATE"));
            }
            let Some(picture) = item.picture.as_deref() else {
                return Err(format!("{display} no tiene PIC"));
            };
            let slot = match &item.name {
                None => Slot::Filler(storage_width(picture)),
                Some(field) => match self.syms.get(field) {
                    Some(Sym::Field { var, array: false }) => {
                        let place = Place::scalar(*var);
                        match self.pictures.get(var) {
                            Some(Pic::Numeric(numeric)) => {
                                if picture.contains('P') {
                                    return Err(format!("{display} usa P en la PIC"));
                                }
                                Slot::Numeric(place, *numeric, numeric.digits + numeric.scale)
                            }
                            _ if self.program.var(*var).ty == Type::Str => {
                                Slot::Alpha(place, picture_length(picture) as u32)
                            }
                            _ => return Err(format!("{display} tiene un tipo no soportado")),
                        }
                    }
                    Some(Sym::Broken { reason, .. }) => return Err(reason.clone()),
                    _ => return Err(format!("{display} no se pudo ubicar en el registro")),
                },
            };
            width += slot.width();
            slots.push(slot);
        }
        Ok(Layout { slots, width })
    }

    fn compose(&self, layout: &Layout) -> Expr {
        let mut parts = layout.slots.iter().map(|slot| match slot {
            Slot::Alpha(place, width) => match self.pictures.get(&place.var) {
                Some(Pic::Alpha(fitted)) if fitted == width => place.as_expr(),
                _ => Expr::Builtin(Builtin::Pad(*width), vec![place.as_expr()]),
            },
            Slot::Numeric(place, picture, _) => {
                Expr::Builtin(Builtin::RecordDigits(*picture), vec![place.as_expr()])
            }
            Slot::Filler(width) => Expr::Str(" ".repeat(*width as usize)),
        });
        let first = parts.next().unwrap_or_else(|| Expr::Str(String::new()));
        parts.fold(first, |text, part| Expr::binary(BinOp::Add, text, part))
    }

    fn distribute(&self, layout: &Layout, source: Expr) -> Vec<Stmt> {
        let mut out = Vec::new();
        let mut offset = 0u32;
        let whole = layout.slots.len() == 1;
        for slot in &layout.slots {
            let piece = if whole && offset == 0 {
                Expr::Builtin(Builtin::Pad(slot.width()), vec![source.clone()])
            } else {
                Expr::Builtin(
                    Builtin::RecordSlice,
                    vec![
                        source.clone(),
                        Expr::Int(i64::from(offset) + 1),
                        Expr::Int(i64::from(slot.width())),
                    ],
                )
            };
            match slot {
                Slot::Alpha(place, _) => out.push(self.assign(place.clone(), piece, false)),
                Slot::Numeric(place, picture, _) => out.push(self.assign(
                    place.clone(),
                    Expr::Builtin(Builtin::RecordNum(*picture), vec![piece]),
                    false,
                )),
                Slot::Filler(_) => {}
            }
            offset += slot.width();
        }
        out
    }

    fn file(&self, name: &str) -> R<FileInfo> {
        match self.files.get(name) {
            Some(FileEntry::Ready(info)) => Ok((**info).clone()),
            Some(FileEntry::Broken(reason)) => skip(
                Code::CobolFileIo,
                format!("El archivo {name} no se traduce: {reason}"),
            ),
            None => skip(
                Code::CobolFileIo,
                format!("{name} no es un archivo declarado con SELECT y FD"),
            ),
        }
    }

    fn file_call(&self, info: &FileInfo, value: Expr) -> Vec<Stmt> {
        let mut out = vec![self.assign(Place::scalar(info.status), value, false)];
        out.extend(info.sync.iter().cloned());
        out
    }

    fn group_layout(&self, name: &str) -> R<Option<Layout>> {
        match self.syms.get(name) {
            Some(Sym::Group) => match self.layout(name) {
                Ok(layout) => Ok(Some(layout)),
                Err(reason) => skip(Code::CobolFileIo, format!("{name}: {reason}")),
            },
            _ => Ok(None),
        }
    }

    pub(super) fn open_files(&mut self, groups: &[(OpenMode, Vec<String>)]) -> R<Vec<Stmt>> {
        let mut out = Vec::new();
        for (mode, files) in groups {
            let mode = match mode {
                OpenMode::Input => FileMode::Input,
                OpenMode::Output => FileMode::Output,
                OpenMode::Extend => FileMode::Extend,
                OpenMode::InputOutput => {
                    return skip(
                        Code::CobolFileIo,
                        "OPEN I-O no se traduce; solo INPUT, OUTPUT y EXTEND",
                    );
                }
            };
            for name in files {
                let info = self.file(name)?;
                let call = Expr::Builtin(
                    Builtin::FileOpen(mode, info.format),
                    vec![
                        Expr::Str(name.clone()),
                        info.path.clone(),
                        Expr::Bool(info.optional),
                        Expr::Bool(info.strict),
                    ],
                );
                out.extend(self.file_call(&info, call));
            }
        }
        self.tracker.translated(Rule::CobolFile, self.line);
        Ok(out)
    }

    pub(super) fn close_files(&mut self, files: &[String]) -> R<Vec<Stmt>> {
        let mut out = Vec::new();
        for name in files {
            let info = self.file(name)?;
            let call = Expr::Builtin(
                Builtin::FileClose,
                vec![Expr::Str(name.clone()), Expr::Bool(info.strict)],
            );
            out.extend(self.file_call(&info, call));
        }
        self.tracker.translated(Rule::CobolFile, self.line);
        Ok(out)
    }

    pub(super) fn read_file(&mut self, stmt: &ast::Stmt, read: &ast::Read) -> R<Vec<Stmt>> {
        let info = self.file(&read.file)?;
        let line = stmt.line;
        let buffer = self.temp("REGISTRO-LEIDO", Type::Str);
        let mut ok = vec![self.assign(
            Place::scalar(buffer),
            Expr::Builtin(Builtin::FileRecord, vec![Expr::Str(read.file.clone())]),
            false,
        )];
        for (_, layout) in &info.records {
            ok.extend(self.distribute(layout, Expr::Var(buffer)));
        }
        if let Some(into) = &read.into {
            if let Some(layout) = self.group_layout(&into.name)? {
                let mut source = Expr::Var(buffer);
                if layout.width > info.width {
                    source = Expr::Builtin(Builtin::Pad(layout.width), vec![source]);
                }
                ok.extend(self.distribute(&layout, source));
            } else {
                let single = match info.records.as_slice() {
                    [(record, layout)] if layout.slots.len() == 1 => {
                        matches!(self.syms.get(record), Some(Sym::Field { .. }))
                            .then(|| record.clone())
                    }
                    _ => None,
                };
                match single {
                    Some(record) => {
                        let moved = ast::Stmt {
                            kind: StmtKind::Move {
                                from: ast::Expr::Ref(ast::Ref {
                                    name: record,
                                    qualifiers: Vec::new(),
                                    subscripts: Vec::new(),
                                    refmod: false,
                                    slice: None,
                                    line,
                                }),
                                to: vec![into.clone()],
                                corresponding: false,
                            },
                            line,
                            text: stmt.text.clone(),
                        };
                        ok.extend(self.try_stmt(&moved)?);
                        self.line = line;
                    }
                    None => {
                        let place = self.place(into)?;
                        if place.ty(&self.program) != Type::Str {
                            return skip(
                                Code::CobolFileIo,
                                "READ INTO un campo numérico desde un registro de grupo no se traduce",
                            );
                        }
                        let value = self.fit(place.var, Expr::Var(buffer));
                        ok.push(self.assign(place, value, false));
                    }
                }
            }
        }
        if let Some(body) = &read.not_at_end {
            ok.extend(self.block(body)?);
        }
        let mut otherwise = Vec::new();
        if let Some(body) = &read.at_end {
            let at_end = self.block(body)?;
            otherwise.push(Stmt::If {
                cond: Expr::binary(BinOp::Eq, Expr::Var(info.status), Expr::Str("10".into())),
                then_body: at_end,
                else_body: Vec::new(),
            });
        }
        self.line = line;
        let call = Expr::Builtin(
            Builtin::FileRead,
            vec![
                Expr::Str(read.file.clone()),
                Expr::Int(i64::from(info.width)),
                Expr::Bool(info.strict),
                Expr::Bool(read.at_end.is_some()),
            ],
        );
        let mut out = self.file_call(&info, call);
        out.push(Stmt::If {
            cond: Expr::binary(BinOp::Lt, Expr::Var(info.status), Expr::Str("10".into())),
            then_body: ok,
            else_body: otherwise,
        });
        self.tracker.translated(Rule::CobolFile, line);
        Ok(out)
    }

    pub(super) fn write_file(&mut self, stmt: &ast::Stmt, write: &ast::Write) -> R<Vec<Stmt>> {
        let line = stmt.line;
        let Some(file) = self.record_files.get(&write.record).cloned() else {
            return skip(
                Code::CobolFileIo,
                format!(
                    "{} no es un registro de un FD; WRITE usa el nombre del registro",
                    write.record
                ),
            );
        };
        let info = self.file(&file)?;
        if matches!(info.format, FileFormat::Fixed(_)) && write.advancing.is_some() {
            return skip(
                Code::CobolFileIo,
                "WRITE ADVANCING no se traduce en archivos secuenciales de registros fijos",
            );
        }
        let Some(layout) = info
            .records
            .iter()
            .find(|(name, _)| *name == write.record)
            .map(|(_, layout)| layout.clone())
        else {
            return skip(Code::CobolFileIo, "registro sin formato conocido");
        };
        let mut out = Vec::new();
        let mut line_text = None;
        if let Some(from) = &write.from {
            let source = match from {
                ast::Expr::Ref(reference) => self.group_layout(&reference.name)?,
                _ => None,
            };
            let record_is_field = layout.slots.len() == 1
                && matches!(self.syms.get(&write.record), Some(Sym::Field { .. }));
            if source.is_none() && record_is_field {
                let moved = ast::Stmt {
                    kind: StmtKind::Move {
                        from: from.clone(),
                        to: vec![ast::Ref {
                            name: write.record.clone(),
                            qualifiers: Vec::new(),
                            subscripts: Vec::new(),
                            refmod: false,
                            slice: None,
                            line,
                        }],
                        corresponding: false,
                    },
                    line,
                    text: stmt.text.clone(),
                };
                out.extend(self.try_stmt(&moved)?);
                self.line = line;
            } else {
                let text = match source {
                    Some(source) => self.compose(&source),
                    None => {
                        let value = self.expr(from, Ctx::Value)?;
                        if value.ty(&self.program) != Type::Str {
                            return skip(
                                Code::CobolFileIo,
                                "WRITE FROM un valor numérico sobre un registro de grupo no se traduce",
                            );
                        }
                        value
                    }
                };
                let buffer = self.temp("REGISTRO-LEIDO", Type::Str);
                out.push(self.assign(
                    Place::scalar(buffer),
                    Expr::Builtin(Builtin::Pad(layout.width), vec![text]),
                    false,
                ));
                out.extend(self.distribute(&layout, Expr::Var(buffer)));
                line_text = Some(Expr::Var(buffer));
            }
        }
        let (when, lines) = match &write.advancing {
            None => (0, Expr::Int(0)),
            Some((before, advance)) => {
                let lines = match advance {
                    Advance::Page => Expr::Int(-1),
                    Advance::Lines(lines) => {
                        let value = self.expr(lines, Ctx::Value)?;
                        if !value.ty(&self.program).is_integral() {
                            return skip(
                                Code::CobolFileIo,
                                "ADVANCING con un valor que no es un entero no se traduce",
                            );
                        }
                        value
                    }
                };
                (if *before { 2 } else { 1 }, lines)
            }
        };
        let call = Expr::Builtin(
            Builtin::FileWrite,
            vec![
                Expr::Str(file.clone()),
                line_text.unwrap_or_else(|| self.compose(&layout)),
                Expr::Int(when),
                lines,
                Expr::Bool(info.strict),
            ],
        );
        out.extend(self.file_call(&info, call));
        self.tracker.translated(Rule::CobolFile, line);
        Ok(out)
    }
}
