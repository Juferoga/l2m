use crate::engine::ir::{BinOp, Builtin, Expr, Program, Type, UnOp};
use crate::engine::rtl::Rtl;

type Lowered = Result<Expr, String>;

pub fn is_constant(key: &str) -> bool {
    matches!(key, "maxint" | "maxlongint")
}

pub fn constant(key: &str) -> Option<Expr> {
    match key {
        "maxint" | "maxlongint" => Some(Expr::Int(i64::from(i32::MAX))),
        _ => None,
    }
}

pub fn rtl_type(key: &str) -> Option<Type> {
    Some(match key {
        "tdatetime" | "tdate" | "ttime" => Type::Float,
        "tguid" => Type::Str,
        "tbytes" => Type::Dynamic(Box::new(Type::Int)),
        _ => return None,
    })
}

pub fn is_statement(key: &str) -> bool {
    matches!(key, "assert" | "delete" | "insert" | "setlength")
}

pub fn ord_of_char(value: Expr) -> Expr {
    Expr::binary(
        BinOp::Sub,
        Expr::Builtin(Builtin::Ord, vec![value]),
        Expr::Int(1),
    )
}

pub fn delete(text: Expr, from: Expr, count: Expr) -> Expr {
    rtl(Rtl::Delete, vec![text, from, count])
}

pub fn insert(piece: Expr, text: Expr, at: Expr) -> Expr {
    rtl(Rtl::Insert, vec![piece, text, at])
}

pub fn pure(expr: &Expr) -> bool {
    let mut clean = true;
    expr.walk(&mut |inner| {
        if matches!(
            inner,
            Expr::Call(..)
                | Expr::Method { .. }
                | Expr::Super { .. }
                | Expr::New { .. }
                | Expr::Builtin(Builtin::Rtl(Rtl::Now | Rtl::NewGuid), _)
        ) {
            clean = false;
        }
    });
    clean
}

pub fn set_length(text: Expr, size: Expr) -> Expr {
    rtl(Rtl::SetLength, vec![text, size])
}

pub fn assertion(condition: Expr, message: Option<&str>) -> (Expr, String) {
    let text = match message {
        Some(message) if !message.is_empty() => format!("Assertion failed: {message}"),
        _ => "Assertion failed".to_string(),
    };
    (Expr::negated(condition), text)
}

pub fn replace(text: Expr, from: Expr, to: Expr, all: bool) -> Expr {
    let op = if all {
        Rtl::ReplaceAll
    } else {
        Rtl::ReplaceFirst
    };
    rtl(op, vec![text, from, to])
}

pub fn function(program: &Program, key: &str, args: &[Expr]) -> Option<Lowered> {
    let types: Vec<Type> = args.iter().map(|arg| program.ty(arg)).collect();
    let numeric = |index: usize| types.get(index).is_some_and(Type::is_numeric);
    let integral = |index: usize| types.get(index).is_some_and(Type::is_integral);
    let text = |index: usize| types.get(index) == Some(&Type::Str);
    let count = args.len();
    let arity = |wanted: usize, name: &str| -> Result<(), String> {
        if count == wanted {
            Ok(())
        } else {
            Err(format!("{name} con {count} argumentos no está soportada"))
        }
    };
    let result = match key {
        "max" | "min" => (|| {
            arity(2, key)?;
            if !(numeric(0) && numeric(1)) {
                return Err(format!("{key} solo se traduce sobre valores numéricos"));
            }
            let builtin = if key == "max" {
                Builtin::Max
            } else {
                Builtin::Min
            };
            Ok(Expr::Builtin(builtin, args.to_vec()))
        })(),
        "floor" | "ceil" => (|| {
            arity(1, key)?;
            if !numeric(0) {
                return Err(format!("{key} solo se traduce sobre valores numéricos"));
            }
            let value = args[0].clone();
            if key == "floor" {
                return Ok(Expr::Builtin(Builtin::Floor, vec![value]));
            }
            let negated = Expr::Unary(UnOp::Neg, Box::new(value));
            Ok(Expr::Unary(
                UnOp::Neg,
                Box::new(Expr::Builtin(Builtin::Floor, vec![negated])),
            ))
        })(),
        "frac" => (|| {
            arity(1, key)?;
            if !numeric(0) {
                return Err("Frac solo se traduce sobre valores numéricos".into());
            }
            let value = args[0].clone();
            if !pure(&value) {
                return Err("Frac evalúa dos veces su argumento; use una variable".into());
            }
            Ok(Expr::binary(
                BinOp::Sub,
                value.clone(),
                Expr::Builtin(Builtin::Trunc, vec![value]),
            ))
        })(),
        "chr" => (|| {
            arity(1, key)?;
            if !integral(0) {
                return Err("Chr solo se traduce sobre enteros".into());
            }
            let shifted = Expr::binary(BinOp::Add, args[0].clone(), Expr::Int(1));
            Ok(Expr::Builtin(Builtin::Char, vec![shifted]))
        })(),
        "sametext" => (|| {
            arity(2, key)?;
            if !(text(0) && text(1)) {
                return Err("SameText solo se traduce sobre cadenas".into());
            }
            Ok(Expr::binary(
                BinOp::Eq,
                Expr::Builtin(Builtin::Lower, vec![args[0].clone()]),
                Expr::Builtin(Builtin::Lower, vec![args[1].clone()]),
            ))
        })(),
        "trimleft" | "trimright" => (|| {
            arity(1, key)?;
            if !text(0) {
                return Err(format!("{key} solo se traduce sobre cadenas"));
            }
            let builtin = if key == "trimleft" {
                Builtin::TrimStart
            } else {
                Builtin::TrimEnd
            };
            Ok(Expr::Builtin(builtin, args.to_vec()))
        })(),
        "leftstr" | "rightstr" | "midstr" => (|| {
            let wanted = if key == "midstr" { 3 } else { 2 };
            arity(wanted, key)?;
            if !text(0) || !(1..wanted).all(integral) {
                return Err(format!("{key} requiere una cadena y enteros"));
            }
            let value = args[0].clone();
            if key == "rightstr" && !(pure(&args[0]) && pure(&args[1])) {
                return Err("RightStr evalúa dos veces sus argumentos; use variables".into());
            }
            Ok(match key {
                "leftstr" => slice(value, Expr::Int(1), args[1].clone()),
                "rightstr" => {
                    let start = Expr::binary(
                        BinOp::Add,
                        Expr::binary(BinOp::Sub, length(value.clone()), args[1].clone()),
                        Expr::Int(1),
                    );
                    slice(value, start, args[1].clone())
                }
                _ => slice(value, args[1].clone(), args[2].clone()),
            })
        })(),
        "posex" => (|| {
            if count != 2 && count != 3 {
                return Err(format!("PosEx con {count} argumentos no está soportada"));
            }
            if !(text(0) && text(1)) || (count == 3 && !integral(2)) {
                return Err("PosEx requiere dos cadenas y un entero".into());
            }
            let start = args.get(2).cloned().unwrap_or(Expr::Int(1));
            Ok(rtl(
                Rtl::PosEx,
                vec![args[0].clone(), args[1].clone(), start],
            ))
        })(),
        "stringofchar" => (|| {
            arity(2, key)?;
            if !text(0) || !integral(1) {
                return Err("StringOfChar requiere un carácter y un entero".into());
            }
            Ok(rtl(Rtl::StringOfChar, args.to_vec()))
        })(),
        "inttohex" => (|| {
            arity(2, key)?;
            if !integral(0) || !integral(1) {
                return Err("IntToHex solo se traduce sobre enteros".into());
            }
            Ok(rtl(Rtl::IntToHex, args.to_vec()))
        })(),
        "strtointdef" => (|| {
            arity(2, key)?;
            if !text(0) || !integral(1) {
                return Err("StrToIntDef requiere una cadena y un entero".into());
            }
            Ok(rtl(Rtl::StrToIntDef, args.to_vec()))
        })(),
        "strtofloatdef" => (|| {
            arity(2, key)?;
            if !text(0) || !numeric(1) {
                return Err("StrToFloatDef requiere una cadena y un número".into());
            }
            Ok(rtl(Rtl::StrToFloatDef, args.to_vec()))
        })(),
        "ifthen" => (|| {
            arity(3, key)?;
            if types.first() != Some(&Type::Bool) {
                return Err("IfThen requiere una condición booleana".into());
            }
            let comparable = (text(1) && text(2)) || (types[1] == types[2] && numeric(1));
            if !comparable {
                return Err("IfThen solo se traduce con dos valores del mismo tipo".into());
            }
            if !(pure(&args[1]) && pure(&args[2])) {
                return Err("IfThen evalúa ambos valores; use variables sin efectos".into());
            }
            Ok(rtl(Rtl::IfThen, args.to_vec()))
        })(),
        "sin" | "cos" | "arctan" | "ln" | "exp" => (|| {
            arity(1, key)?;
            if !numeric(0) {
                return Err(format!("{key} solo se traduce sobre valores numéricos"));
            }
            let op = match key {
                "sin" => Rtl::Sin,
                "cos" => Rtl::Cos,
                "arctan" => Rtl::ArcTan,
                "ln" => Rtl::Ln,
                _ => Rtl::Exp,
            };
            Ok(rtl(op, args.to_vec()))
        })(),
        "power" => (|| {
            arity(2, key)?;
            if !(numeric(0) && numeric(1)) {
                return Err("Power solo se traduce sobre valores numéricos".into());
            }
            Ok(rtl(Rtl::Power, args.to_vec()))
        })(),
        "inrange" => (|| {
            arity(3, key)?;
            if !(numeric(0) && numeric(1) && numeric(2)) {
                return Err("InRange solo se traduce sobre valores numéricos".into());
            }
            if !pure(&args[0]) {
                return Err(
                    "InRange evalúa dos veces su primer argumento; use una variable".into(),
                );
            }
            Ok(Expr::binary(
                BinOp::And,
                Expr::binary(BinOp::Ge, args[0].clone(), args[1].clone()),
                Expr::binary(BinOp::Le, args[0].clone(), args[2].clone()),
            ))
        })(),
        "ensurerange" => (|| {
            arity(3, key)?;
            if !(numeric(0) && numeric(1) && numeric(2)) {
                return Err("EnsureRange solo se traduce sobre valores numéricos".into());
            }
            let floored = Expr::Builtin(Builtin::Max, vec![args[0].clone(), args[1].clone()]);
            Ok(Expr::Builtin(Builtin::Min, vec![floored, args[2].clone()]))
        })(),
        _ => return None,
    };
    Some(result)
}

fn rtl(op: Rtl, args: Vec<Expr>) -> Expr {
    Expr::Builtin(Builtin::Rtl(op), args)
}

fn slice(text: Expr, start: Expr, count: Expr) -> Expr {
    rtl(Rtl::Slice, vec![text, start, count])
}

fn length(text: Expr) -> Expr {
    Expr::Builtin(Builtin::Length, vec![text])
}
