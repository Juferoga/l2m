use crate::engine::cobol::ast::{self, Literal};
use crate::engine::ir::{Picture, Type};

#[derive(Clone, Copy)]
pub(super) enum Pic {
    Numeric(Picture),
    Alpha(u32),
}

pub(super) const MAX_PICTURE_LENGTH: usize = 65_535;

pub(super) fn picture_length(picture: &str) -> usize {
    let chars: Vec<char> = picture.chars().collect();
    let mut total = 0usize;
    let mut index = 0;
    while index < chars.len() {
        if chars.get(index + 1) == Some(&'(') {
            let mut end = index + 2;
            let mut digits = String::new();
            while end < chars.len() && chars[end] != ')' {
                digits.push(chars[end]);
                end += 1;
            }
            let count = digits.parse::<usize>().unwrap_or(usize::MAX).max(1);
            total = total.saturating_add(count);
            index = end + 1;
        } else {
            total = total.saturating_add(1);
            index += 1;
        }
    }
    total
}

pub(super) fn expand_picture(picture: &str) -> Vec<char> {
    let chars: Vec<char> = picture.chars().collect();
    let mut out = Vec::new();
    let mut index = 0;
    while index < chars.len() && out.len() < MAX_PICTURE_LENGTH {
        let symbol = chars[index];
        if chars.get(index + 1) == Some(&'(') {
            let mut end = index + 2;
            let mut digits = String::new();
            while end < chars.len() && chars[end] != ')' {
                digits.push(chars[end]);
                end += 1;
            }
            let count = digits
                .parse::<usize>()
                .unwrap_or(1)
                .clamp(1, MAX_PICTURE_LENGTH - out.len());
            out.extend(std::iter::repeat_n(symbol, count));
            index = end + 1;
        } else {
            out.push(symbol);
            index += 1;
        }
    }
    out
}

pub(super) fn picture_type(item: &ast::DataItem) -> Type {
    let usage = item.usage.as_deref().unwrap_or("");
    if matches!(
        usage,
        "COMP-1" | "COMP-2" | "COMPUTATIONAL-1" | "COMPUTATIONAL-2"
    ) {
        return Type::Float;
    }
    if usage == "INDEX" {
        return Type::Int;
    }
    let Some(picture) = &item.picture else {
        return match &item.value {
            Some(Literal::Num(text)) if text.contains('.') => Type::Decimal(
                text.split_once('.')
                    .map(|(_, f)| f.len() as u32)
                    .unwrap_or(0),
            ),
            Some(Literal::Num(_)) => Type::Int,
            _ => Type::Str,
        };
    };
    let symbols = expand_picture(picture);
    let alphanumeric = symbols.iter().any(|ch| matches!(ch, 'X' | 'A' | 'N' | 'G'));
    let edited = symbols.iter().any(|ch| {
        matches!(
            ch,
            'Z' | '*' | '$' | '+' | '-' | ',' | '.' | 'B' | '0' | '/' | 'C' | 'R' | 'D' | 'E'
        )
    });
    if alphanumeric || edited {
        return Type::Str;
    }
    let mut integer = 0;
    let mut scale = 0;
    let mut after_point = false;
    for symbol in symbols {
        match symbol {
            'V' => after_point = true,
            '9' if after_point => scale += 1,
            '9' => integer += 1,
            _ => {}
        }
    }
    if scale > 0 {
        Type::Decimal(scale)
    } else if integer <= 9 {
        Type::Int
    } else if integer <= 18 {
        Type::Long
    } else {
        Type::Decimal(0)
    }
}

pub(super) struct EditMask {
    pub(super) symbols: Vec<char>,
    pub(super) integer: u32,
    pub(super) scale: u32,
    pub(super) leading_sign: bool,
    pub(super) trailing_sign: bool,
}

pub(super) fn edit_mask(picture: &str) -> Option<EditMask> {
    let mut symbols = expand_picture(picture);
    let leading_sign = symbols.first() == Some(&'-');
    if leading_sign {
        symbols.remove(0);
    }
    let trailing_sign = !leading_sign && symbols.last() == Some(&'-');
    if trailing_sign {
        symbols.pop();
    }
    if symbols.is_empty()
        || !symbols.iter().all(|ch| matches!(ch, 'Z' | '9' | ',' | '.'))
        || !symbols.iter().any(|ch| matches!(ch, 'Z' | ',' | '.'))
            && !leading_sign
            && !trailing_sign
    {
        return None;
    }
    if symbols.iter().filter(|ch| **ch == '.').count() > 1 {
        return None;
    }
    let point = symbols.iter().position(|ch| *ch == '.');
    let (whole, fraction) = match point {
        Some(point) => (&symbols[..point], &symbols[point + 1..]),
        None => (&symbols[..], &symbols[..0]),
    };
    if fraction.contains(&',') {
        return None;
    }
    let integer = whole.iter().filter(|ch| matches!(ch, 'Z' | '9')).count() as u32;
    let scale = fraction.len() as u32;
    if integer + scale == 0 || integer + scale > 30 {
        return None;
    }
    Some(EditMask {
        symbols,
        integer,
        scale,
        leading_sign,
        trailing_sign,
    })
}

pub(super) fn edited_blank(mask: &EditMask) -> bool {
    !mask.symbols.contains(&'9')
}

pub(super) fn edited_width(mask: &EditMask) -> usize {
    mask.symbols.len() + usize::from(mask.leading_sign) + usize::from(mask.trailing_sign)
}

pub(super) fn edited_zero(mask: &EditMask) -> String {
    if edited_blank(mask) {
        return " ".repeat(edited_width(mask));
    }
    let mut fixed = false;
    let mut out = String::new();
    if mask.leading_sign {
        out.push(' ');
    }
    for &symbol in &mask.symbols {
        fixed |= matches!(symbol, '9' | '.');
        out.push(match symbol {
            '9' => '0',
            '.' => '.',
            _ if !fixed => ' ',
            'Z' => '0',
            _ => ',',
        });
    }
    if mask.trailing_sign {
        out.push(' ');
    }
    out
}

pub(super) fn picture_info(item: &ast::DataItem) -> Option<Pic> {
    let usage = item.usage.as_deref().unwrap_or("");
    if matches!(
        usage,
        "COMP-1" | "COMP-2" | "COMPUTATIONAL-1" | "COMPUTATIONAL-2" | "INDEX"
    ) {
        return None;
    }
    let symbols = expand_picture(item.picture.as_deref()?);
    if symbols.iter().all(|ch| matches!(ch, 'X' | 'A')) {
        return Some(Pic::Alpha(symbols.len() as u32));
    }
    if !symbols.iter().all(|ch| matches!(ch, '9' | 'V' | 'S')) {
        return None;
    }
    let mut picture = Picture {
        digits: 0,
        scale: 0,
        signed: false,
    };
    let mut after_point = false;
    for symbol in symbols {
        match symbol {
            'S' => picture.signed = true,
            'V' => after_point = true,
            _ if after_point => picture.scale += 1,
            _ => picture.digits += 1,
        }
    }
    (picture.digits + picture.scale <= 18).then_some(Pic::Numeric(picture))
}

pub(super) fn display_size(item: &ast::DataItem) -> Option<u32> {
    if !matches!(item.usage.as_deref(), None | Some("DISPLAY")) {
        return None;
    }
    let symbols = expand_picture(item.picture.as_deref()?);
    let size = symbols
        .iter()
        .filter(|ch| !matches!(ch, 'S' | 'V' | 'P'))
        .count();
    u32::try_from(size).ok().filter(|size| *size > 0)
}

pub(super) fn fit_text(text: &str, width: u32) -> String {
    let width = width as usize;
    let mut out: String = text.chars().take(width).collect();
    let length = out.chars().count();
    out.extend(std::iter::repeat_n(' ', width - length));
    out
}
