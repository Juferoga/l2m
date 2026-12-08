use crate::engine::delphi::{lexer, parser};
use crate::engine::rtl::Rtl;

use super::*;

const DAYS_IN_MONTH: &str = "function RtlDaysInMonth(Year, Month: Integer): Integer;
begin
  if Month = 2 then
  begin
    if (Year mod 4 = 0) and ((Year mod 100 <> 0) or (Year mod 400 = 0)) then
      Result := 29
    else
      Result := 28;
  end
  else if (Month = 4) or (Month = 6) or (Month = 9) or (Month = 11) then
    Result := 30
  else
    Result := 31;
end;";

const DATE_TIME_PART: &str = "function RtlDateTimePart(Value: TDateTime; Part: Integer): Integer;
var
  Day, Millis, Year, Month, Count: Integer;
begin
  Day := Trunc(Value);
  Millis := Trunc(Abs(Value - Day) * 86400000 + 0.5);
  if Millis >= 86400000 then
  begin
    Millis := 0;
    if Value < 0 then
      Day := Day - 1
    else
      Day := Day + 1;
  end;
  if Part = 4 then
    Result := Millis div 3600000
  else if Part = 5 then
    Result := Millis div 60000 mod 60
  else if Part = 6 then
    Result := Millis div 1000 mod 60
  else
  begin
    Day := Day + 693593;
    if Day < 0 then
      Result := 0
    else
    begin
      Year := 1 + 400 * (Day div 146097);
      Day := Day mod 146097;
      Count := Day div 36524;
      if Count = 4 then
        Count := 3;
      Year := Year + 100 * Count;
      Day := Day - 36524 * Count;
      Year := Year + 4 * (Day div 1461);
      Day := Day mod 1461;
      Count := Day div 365;
      if Count = 4 then
        Count := 3;
      Year := Year + Count;
      Day := Day - 365 * Count;
      Month := 1;
      while Day >= RtlDaysInMonth(Year, Month) do
      begin
        Day := Day - RtlDaysInMonth(Year, Month);
        Month := Month + 1;
      end;
      if Part = 1 then
        Result := Year
      else if Part = 2 then
        Result := Month
      else
        Result := Day + 1;
    end;
  end;
end;";

const PAD: &str = "function RtlPad(Value, Width: Integer): string;
begin
  Result := IntToStr(Value);
  while Length(Result) < Width do
    Result := '0' + Result;
end;";

const ENCODE_DATE: &str = "function EncodeDate(Year, Month, Day: Integer): TDateTime;
var
  Before, Index: Integer;
begin
  if (Year < 1) or (Year > 9999) or (Month < 1) or (Month > 12) or (Day < 1)
    or (Day > RtlDaysInMonth(Year, Month)) then
    FAILURE;
  Before := 0;
  for Index := 1 to Month - 1 do
    Before := Before + RtlDaysInMonth(Year, Index);
  Index := Year - 1;
  Result := Index * 365 + Index div 4 - Index div 100 + Index div 400 + Before + Day - 693594;
end;";

const RAISE_CONVERT: &str = "raise EConvertError.CreateFmt('%d-%d-%d is not a valid date specification', [Year, Month, Day])";

const ASSERT_CONVERT: &str = "Assert(False, 'Invalid argument to date encode')";

const DAYS_BETWEEN: &str = "function DaysBetween(const ANow, AThen: TDateTime): Integer;
var
  Span: Double;
begin
  Span := Abs(ANow - AThen);
  if ((ANow > 0) and (AThen < 0)) or ((ANow < 0) and (AThen > 0)) then
    Span := Span - 0.5;
  Result := Trunc(Span + 0.5 / 86400000);
end;";

const INC_DAY: &str = "function IncDay(const AValue: TDateTime; const ANumberOfDays: Integer): TDateTime;
var
  Shifted: Double;
begin
  Shifted := AValue + ANumberOfDays;
  if (AValue >= 0) and (Shifted < -2.2204460493E-16) then
    Shifted := Trunc(Shifted - 1.0 + 2.2204460493E-16) - Frac(1.0 + 2.2204460493E-16 + Frac(Shifted))
  else if (AValue <= -1.0) and (Shifted > -1.0 + 2.2204460493E-16) then
    Shifted := Trunc(Shifted + 1.0 - 2.2204460493E-16) + Frac(1.0 - Abs(Frac(1.0 + Shifted)));
  Result := Shifted;
end;";

const DATE: &str = "function Date: TDateTime;
begin
  Result := Trunc(Now);
end;";

const TIME: &str = "function Time: TDateTime;
var
  Value: TDateTime;
begin
  Value := Now;
  Result := Value - Trunc(Value);
end;";

const GUID_TO_STRING: &str = "function GUIDToString(const Value: TGUID): string;
begin
  if Value = '' then
    Result := '{00000000-0000-0000-0000-000000000000}'
  else
    Result := UpperCase(Value);
end;";

const PRELUDE: &[(&str, &str)] = &[
    ("rtldaysinmonth", DAYS_IN_MONTH),
    ("rtldatetimepart", DATE_TIME_PART),
    ("rtlpad", PAD),
    ("encodedate", ENCODE_DATE),
    ("daysbetween", DAYS_BETWEEN),
    ("incday", INC_DAY),
    ("date", DATE),
    ("time", TIME),
    ("guidtostring", GUID_TO_STRING),
];

const STATEMENTS: &[&str] = &["decodedate", "createguid"];

const EXPRESSIONS: &[&str] = &["now", "formatdatetime"];

#[derive(Default)]
pub(super) struct DateState {
    depth: usize,
    routines: HashMap<String, RoutineId>,
    formats: Vec<(String, RoutineId)>,
}

pub(super) fn is_date_name(key: &str) -> bool {
    PRELUDE.iter().any(|(name, _)| *name == key)
        || STATEMENTS.contains(&key)
        || EXPRESSIONS.contains(&key)
}

pub(super) fn is_date_statement(key: &str) -> bool {
    STATEMENTS.contains(&key)
}

fn date_part(part: i64, width: i64, short_year: bool) -> String {
    let value = format!("RtlDateTimePart(Value, {part})");
    let value = if short_year {
        format!("{value} mod 100")
    } else {
        value
    };
    format!("RtlPad({value}, {width})")
}

fn pascal_literal(text: &str) -> String {
    format!("'{}'", text.replace('\'', "''"))
}

pub(super) fn format_terms(pattern: &str) -> Result<Vec<String>, String> {
    if pattern.is_empty() {
        return Err("FormatDateTime con formato vacío no se traduce".into());
    }
    let chars: Vec<char> = pattern.chars().collect();
    let mut terms = Vec::new();
    let mut literal = String::new();
    let mut after_hour = false;
    let mut index = 0;
    while index < chars.len() {
        let current = chars[index];
        if current == '"' || current == '\'' {
            let end = chars[index + 1..]
                .iter()
                .position(|ch| *ch == current)
                .map_or(chars.len(), |offset| index + 1 + offset);
            literal.extend(&chars[index + 1..end]);
            index = end + 1;
            continue;
        }
        if !current.is_ascii_alphabetic() {
            match current {
                '/' => literal.push('-'),
                ' ' => {
                    after_hour = false;
                    literal.push(' ');
                }
                other => literal.push(other),
            }
            index += 1;
            continue;
        }
        let letter = current.to_ascii_lowercase();
        let count = chars[index..]
            .iter()
            .take_while(|ch| ch.to_ascii_lowercase() == letter)
            .count();
        index += count;
        let width = if count >= 2 { 2 } else { 1 };
        let term = match letter {
            'y' if count <= 2 => date_part(1, 2, true),
            'y' => date_part(1, 4, false),
            'm' if count <= 2 && after_hour => date_part(5, width, false),
            'm' | 'd' if count <= 2 => date_part(if letter == 'm' { 2 } else { 3 }, width, false),
            'h' => date_part(4, width, false),
            'n' => date_part(5, width, false),
            's' => date_part(6, width, false),
            _ => {
                let spelled: String = chars[index - count..index].iter().collect();
                return Err(format!(
                    "El especificador {spelled} de FormatDateTime no está soportado"
                ));
            }
        };
        after_hour = letter == 'h';
        if !literal.is_empty() {
            terms.push(pascal_literal(&std::mem::take(&mut literal)));
        }
        terms.push(term);
    }
    if !literal.is_empty() {
        terms.push(pascal_literal(&literal));
    }
    Ok(terms)
}

impl Lower<'_> {
    pub(super) fn date_name(&mut self, key: &str) -> R<Option<Expr>> {
        match key {
            "now" => Ok(Some(now())),
            "date" | "time" => {
                let id = self.prelude(key)?;
                self.strings = true;
                Ok(Some(Expr::Call(id, Vec::new())))
            }
            _ => Ok(None),
        }
    }

    pub(super) fn date_call(
        &mut self,
        key: &str,
        name: &str,
        args: &[ast::Expr],
    ) -> R<Option<Expr>> {
        if !is_date_name(key) || (key.starts_with("rtl") && self.date.depth == 0) {
            return Ok(None);
        }
        let found = match key {
            "now" if args.is_empty() => now(),
            "formatdatetime" => self.format_date_time(args)?,
            "decodedate" | "createguid" => {
                return skip(
                    Code::DelphiUnknown,
                    format!("{name} solo se traduce como sentencia"),
                );
            }
            "now" => {
                return skip(Code::DelphiUnknown, "Now no recibe argumentos");
            }
            _ => {
                let id = self.prelude(key)?;
                let arity = self.program.routine(id).params.len();
                let mut args = args.to_vec();
                if key == "incday" && args.len() == 1 {
                    args.push(ast::Expr::Int("1".into()));
                }
                Expr::Call(id, self.call_args(id, arity, &args, name)?)
            }
        };
        self.strings = true;
        Ok(Some(found))
    }

    pub(super) fn date_stmt(
        &mut self,
        key: &str,
        name: &str,
        args: &[ast::Expr],
        line: usize,
    ) -> R<Vec<Stmt>> {
        let wanted = if key == "createguid" { 1 } else { 4 };
        if args.len() != wanted {
            return skip(
                Code::DelphiUnknown,
                format!("{name} con {} argumentos no está soportada", args.len()),
            );
        }
        if key == "createguid" {
            let guid = Expr::Builtin(Builtin::Rtl(Rtl::NewGuid), Vec::new());
            return self.update_target(&args[0], line, |_, _, ty| match ty {
                Type::Str => Ok(guid.clone()),
                _ => skip(
                    Code::DelphiUnknown,
                    "CreateGUID requiere una variable TGUID",
                ),
            });
        }
        let value = self.expr(&args[0])?;
        if !self.program.ty(&value).is_numeric() {
            return skip(Code::DelphiUnknown, "DecodeDate requiere un TDateTime");
        }
        let part = self.prelude("rtldatetimepart")?;
        let mut out = Vec::new();
        let source = if rtl::pure(&value) {
            value
        } else {
            let temp = self.temp_var("Fecha", Type::Float, line);
            out.push(Stmt::Assign {
                place: Place::scalar(temp),
                value,
                round: Round::Truncate,
            });
            Expr::Var(temp)
        };
        for (position, target) in args[1..].iter().enumerate() {
            let call = Expr::Call(part, vec![source.clone(), Expr::Int(position as i64 + 1)]);
            out.extend(self.update_target(target, line, |_, _, ty| {
                if ty.is_integral() {
                    Ok(call.clone())
                } else {
                    skip(Code::DelphiUnknown, "DecodeDate requiere variables enteras")
                }
            })?);
        }
        self.strings = true;
        Ok(out)
    }

    pub(super) fn guid_member(
        &mut self,
        inner: &ast::Expr,
        member: &str,
        args: &[ast::Expr],
    ) -> Option<R<Expr>> {
        let ast::Expr::Name(owner) = inner else {
            return None;
        };
        if !owner.eq_ignore_ascii_case("tguid")
            || !member.eq_ignore_ascii_case("newguid")
            || self.lookup(owner).is_some()
            || self.types.contains_key("tguid")
        {
            return None;
        }
        if !args.is_empty() {
            return Some(skip(
                Code::DelphiUnknown,
                "TGUID.NewGuid no recibe argumentos",
            ));
        }
        self.strings = true;
        Some(Ok(Expr::Builtin(Builtin::Rtl(Rtl::NewGuid), Vec::new())))
    }

    fn format_date_time(&mut self, args: &[ast::Expr]) -> R<Expr> {
        let [ast::Expr::Str(pattern), value] = args else {
            return skip(
                Code::DelphiUnknown,
                "FormatDateTime solo se traduce con un formato literal y una fecha",
            );
        };
        let id = match self.date.formats.iter().find(|(known, _)| known == pattern) {
            Some((_, id)) => *id,
            None => {
                let terms = match format_terms(pattern) {
                    Ok(terms) => terms,
                    Err(reason) => return skip(Code::DelphiUnknown, reason),
                };
                let routine = format!("RtlFormatDateTime{}", self.date.formats.len() + 1);
                let source = format!(
                    "function {routine}(const Value: TDateTime): string;\nbegin\n  Result := {};\nend;",
                    terms.join(" + ")
                );
                let id = self.lower_prelude(&source)?;
                self.date.formats.push((pattern.clone(), id));
                id
            }
        };
        let args = self.call_args(id, 1, std::slice::from_ref(value), "FormatDateTime")?;
        Ok(Expr::Call(id, args))
    }

    fn prelude(&mut self, key: &str) -> R<RoutineId> {
        if let Some(id) = self.date.routines.get(key) {
            return Ok(*id);
        }
        let Some((_, source)) = PRELUDE.iter().find(|(name, _)| *name == key) else {
            return skip(
                Code::DelphiUnknown,
                format!("La rutina {key} no está soportada"),
            );
        };
        let source = if key == "encodedate" {
            let convert = self.exception_class("EConvertError").is_some()
                && self.program.exception_root().is_some();
            source.replace(
                "FAILURE",
                if convert {
                    RAISE_CONVERT
                } else {
                    ASSERT_CONVERT
                },
            )
        } else {
            source.to_string()
        };
        let id = self.lower_prelude(&source)?;
        self.date.routines.insert(key.to_string(), id);
        Ok(id)
    }

    fn lower_prelude(&mut self, source: &str) -> R<RoutineId> {
        let text = format!("program Rtl;\n{source}\nbegin\nend.\n");
        let tokens = lexer::lex(&text, self.budget)?;
        let ast = parser::parse(&tokens, self.budget)?;
        let Some(routine) = ast.routines.first() else {
            return skip(Code::DelphiUnknown, "La rutina de la RTL no se pudo leer");
        };
        let frame = self.frame.take();
        let globals = std::mem::take(&mut self.globals);
        let tracker = std::mem::take(&mut self.tracker);
        self.date.depth += 1;
        let exceptions = std::mem::take(&mut self.exceptions);
        let strings = self.strings;
        let lowered = self.declare_prelude(routine);
        let outcome = std::mem::replace(&mut self.tracker, tracker).finish();
        self.date.depth -= 1;
        self.frame = frame;
        self.globals = globals;
        self.exceptions = exceptions;
        self.strings = strings;
        let id = lowered?;
        debug_assert!(outcome.warnings.is_empty(), "{:?}", outcome.warnings);
        Ok(id)
    }

    fn declare_prelude(&mut self, routine: &ast::Routine) -> R<RoutineId> {
        let declared = self.declare_routines(&[routine], &[], false)?;
        let Some(Some(id)) = declared.first().copied() else {
            return skip(
                Code::DelphiUnknown,
                "La rutina de la RTL no se pudo declarar",
            );
        };
        self.globals.remove(&routine.name.to_ascii_lowercase());
        self.routine_body(routine, id)?;
        Ok(id)
    }
}

fn now() -> Expr {
    Expr::Builtin(Builtin::Rtl(Rtl::Now), Vec::new())
}
