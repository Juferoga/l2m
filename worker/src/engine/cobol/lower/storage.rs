use std::collections::{HashMap, HashSet};

use super::picture::{
    MAX_PICTURE_LENGTH, Pic, edit_mask, edited_zero, picture_info, picture_length,
};
use super::{MAX_TEXT_STORAGE, ast};
use crate::engine::emit::scaled_literal;
use crate::engine::ir::{StorageFormat, StorageView};
use crate::engine::{Budget, EngineError};

#[derive(Default)]
struct Item {
    children: Vec<usize>,
    alternatives: Vec<usize>,
    original: Option<usize>,
    offset: usize,
    view: Option<StorageView>,
}

#[derive(Clone, Copy, Default)]
struct Context<'a> {
    usage: Option<&'a str>,
    sign: Option<ast::Sign>,
    unsupported: bool,
}

pub(super) struct Layout {
    pub areas: Vec<Vec<u8>>,
    pub views: Vec<Option<StorageView>>,
}

pub(super) fn words(body: &[ast::Stmt], out: &mut HashSet<String>) {
    for stmt in body {
        let text = stmt.text.to_ascii_uppercase();
        out.extend(
            text.split(|ch: char| !(ch.is_ascii_alphanumeric() || ch == '-'))
                .filter(|word| !word.is_empty())
                .map(str::to_string),
        );
        for nested in stmt.nested() {
            words(nested, out);
        }
    }
}

pub(super) fn layout(
    items: &[ast::DataItem],
    words: &HashSet<String>,
    budget: &Budget,
) -> Result<Layout, EngineError> {
    let mut result = Layout {
        areas: Vec::new(),
        views: vec![None; items.len()],
    };
    if !items.iter().any(|item| item.redefines.is_some()) {
        return Ok(result);
    }
    let mut nodes: Vec<Item> = (0..items.len()).map(|_| Item::default()).collect();
    let mut stack: Vec<(usize, Context<'_>)> = Vec::new();
    let mut siblings: HashMap<_, usize> = HashMap::new();
    let mut section = None;
    for (index, item) in items.iter().enumerate() {
        budget.tick()?;
        if section != Some(item.section) {
            stack.clear();
            siblings.clear();
            section = Some(item.section);
        }
        if matches!(item.level, 66 | 78 | 88) {
            continue;
        }
        while stack
            .last()
            .is_some_and(|(parent, _)| item.level == 77 || items[*parent].level >= item.level)
        {
            stack.pop();
        }
        let parent = stack.last().map(|(index, _)| *index);
        let inherited = stack
            .last()
            .map(|(_, context)| *context)
            .unwrap_or_default();
        let context = Context {
            usage: item.usage.as_deref().or(inherited.usage),
            sign: item.sign.or(inherited.sign),
            unsupported: inherited.unsupported
                || !shared_section(item.section)
                || item.occurs.is_some()
                || item.synchronized
                || item.renames
                || item.constant,
        };
        if let Some(parent) = parent {
            nodes[parent].children.push(index);
        }
        if let Some(target) = item.redefines.as_deref()
            && let Some(&original) = siblings.get(&(parent, item.level, target))
        {
            let original = nodes[original].original.unwrap_or(original);
            nodes[index].original = Some(original);
            nodes[original].alternatives.push(index);
        }
        if let Some(name) = item.name.as_deref() {
            siblings.insert((parent, item.level, name), index);
        }
        nodes[index].view = field(item, context);
        if (1..=49).contains(&item.level) {
            stack.push((index, context));
        }
    }
    for index in (0..items.len()).rev() {
        budget.tick()?;
        if nodes[index].children.is_empty() || items[index].picture.is_some() {
            continue;
        }
        if let Some(width) = group_width(items, &mut nodes, index) {
            nodes[index].view = Some(text_view(width));
        }
    }
    let mut nested = vec![false; items.len()];
    for index in (0..items.len()).rev() {
        budget.tick()?;
        let node = &nodes[index];
        nested[index] = node.view.is_some()
            && (node
                .alternatives
                .iter()
                .any(|&other| nodes[other].view.is_some())
                || node.children.iter().any(|&child| nested[child]));
    }
    let mut used = 0;
    for index in 0..items.len() {
        budget.tick()?;
        let Some(original) = nodes[index].view else {
            continue;
        };
        if result.views[index].is_some() || items[index].redefines.is_some() || !nested[index] {
            continue;
        }
        let alternatives = nodes[index]
            .alternatives
            .iter()
            .copied()
            .filter(|&index| nodes[index].view.is_some());
        let referenced = items[index]
            .name
            .as_deref()
            .is_some_and(|name| words.contains(&name.to_ascii_uppercase()));
        if alternatives.clone().next().is_none() && !referenced {
            continue;
        }
        let width = alternatives
            .clone()
            .map(|index| nodes[index].view.unwrap().width)
            .fold(original.width, usize::max);
        if used + width > MAX_TEXT_STORAGE as usize {
            continue;
        }
        let area = result.areas.len();
        let mut bytes = vec![0; width];
        for variant in std::iter::once(index).chain(alternatives) {
            install(items, &nodes, &mut result.views, variant, area, 0);
        }
        initialize(items, &nodes, index, 0, &mut bytes);
        used += width;
        result.areas.push(bytes);
    }
    Ok(result)
}

fn text_view(width: usize) -> StorageView {
    StorageView {
        area: 0,
        offset: 0,
        width,
        format: StorageFormat::Text,
        picture: None,
    }
}

fn field(item: &ast::DataItem, context: Context<'_>) -> Option<StorageView> {
    let picture = item.picture.as_deref()?;
    if context.unsupported || picture_length(picture) > MAX_PICTURE_LENGTH {
        return None;
    }
    let display = matches!(context.usage, None | Some("DISPLAY"));
    let picture = match picture_info(item) {
        Some(Pic::Alpha(width)) => return display.then(|| text_view(width as usize)),
        Some(Pic::Numeric(picture)) => picture,
        None => {
            let edited = display && edit_mask(picture).is_some() && edited_value(item);
            return edited.then(|| text_view(picture_length(picture)));
        }
    };
    let digits = (picture.digits + picture.scale) as usize;
    if digits == 0 {
        return None;
    }
    let (format, width) = match context.usage {
        None | Some("DISPLAY") if !picture.signed => (StorageFormat::Display, digits),
        None | Some("DISPLAY") => match context.sign {
            Some(sign) if sign.separate => (
                StorageFormat::Separate {
                    leading: sign.leading,
                },
                digits + 1,
            ),
            sign => (
                StorageFormat::Overpunch {
                    leading: sign.is_some_and(|sign| sign.leading),
                },
                digits,
            ),
        },
        Some("COMP" | "COMPUTATIONAL" | "BINARY" | "COMP-4" | "COMPUTATIONAL-4") => (
            StorageFormat::Binary,
            match digits {
                1..=4 => 2,
                5..=9 => 4,
                _ => 8,
            },
        ),
        Some("COMP-3" | "COMPUTATIONAL-3" | "PACKED-DECIMAL") => {
            (StorageFormat::Packed, digits / 2 + 1)
        }
        _ => return None,
    };
    Some(StorageView {
        width,
        format,
        picture: Some(picture),
        ..text_view(width)
    })
}

fn shared_section(section: ast::Section) -> bool {
    matches!(section, ast::Section::Working | ast::Section::Local)
}

fn edited_value(item: &ast::DataItem) -> bool {
    matches!(
        item.value,
        None | Some(ast::Literal::Str(_) | ast::Literal::Fig(ast::Fig::Space))
    )
}

fn group_width(items: &[ast::DataItem], nodes: &mut [Item], index: usize) -> Option<usize> {
    let item = &items[index];
    if item.occurs.is_some() || item.synchronized || !shared_section(item.section) {
        return None;
    }
    let mut end = 0;
    for child in 0..nodes[index].children.len() {
        let child = nodes[index].children[child];
        let offset = match nodes[child].original {
            Some(original) => nodes[original].offset,
            None if items[child].redefines.is_some() => return None,
            None => end,
        };
        nodes[child].offset = offset;
        end = end.max(offset + nodes[child].view?.width);
        if end > MAX_TEXT_STORAGE as usize {
            return None;
        }
    }
    Some(end)
}

fn install(
    items: &[ast::DataItem],
    nodes: &[Item],
    views: &mut [Option<StorageView>],
    index: usize,
    area: usize,
    offset: usize,
) {
    let node = &nodes[index];
    if items[index].name.is_some() || items[index].redefines.is_some() {
        views[index] = node.view.map(|view| StorageView {
            area,
            offset,
            ..view
        });
    }
    for &child in &node.children {
        install(
            items,
            nodes,
            views,
            child,
            area,
            offset + nodes[child].offset,
        );
    }
}

fn initialize(
    items: &[ast::DataItem],
    nodes: &[Item],
    index: usize,
    offset: usize,
    bytes: &mut [u8],
) {
    let node = &nodes[index];
    let item = &items[index];
    let view = node.view.unwrap();
    if !node.children.is_empty() && item.value.is_none() {
        for &child in &node.children {
            if nodes[child].original.is_none() {
                initialize(items, nodes, child, offset + nodes[child].offset, bytes);
            }
        }
        return;
    }
    let data = &mut bytes[offset..offset + view.width];
    if let Some(picture) = view.picture {
        let value = match &item.value {
            Some(ast::Literal::Num(text)) => text.as_str(),
            _ => "0",
        };
        let scaled = scaled_literal(value, picture.scale, false)
            .and_then(|value| value.replace('_', "").parse::<i128>().ok())
            .unwrap_or(0);
        let digits = picture.digits + picture.scale;
        let value = scaled.unsigned_abs() % 10u128.pow(digits);
        let negative = picture.signed && scaled < 0 && value != 0;
        match view.format {
            StorageFormat::Text => unreachable!(),
            StorageFormat::Binary => {
                let numeric = if negative {
                    -(value as i64)
                } else {
                    value as i64
                };
                data.copy_from_slice(&numeric.to_be_bytes()[8 - view.width..]);
            }
            StorageFormat::Packed => {
                let digits = format!("{value:0width$}", width = view.width * 2 - 1);
                data[view.width - 1] = if negative {
                    0xD
                } else if picture.signed {
                    0xC
                } else {
                    0xF
                };
                for (at, digit) in digits.bytes().enumerate() {
                    data[at / 2] |= (digit - b'0') << if at % 2 == 0 { 4 } else { 0 };
                }
            }
            format => {
                let digits = format!("{value:0width$}", width = digits as usize);
                match format {
                    StorageFormat::Separate { leading } => {
                        let sign = if negative { b'-' } else { b'+' };
                        if leading {
                            data[0] = sign;
                            data[1..].copy_from_slice(digits.as_bytes());
                        } else {
                            data[view.width - 1] = sign;
                            data[..view.width - 1].copy_from_slice(digits.as_bytes());
                        }
                    }
                    _ => {
                        data.copy_from_slice(digits.as_bytes());
                        if let StorageFormat::Overpunch { leading } = format
                            && negative
                        {
                            data[if leading { 0 } else { view.width - 1 }] += 64;
                        }
                    }
                }
            }
        }
    } else {
        let (text, repeat) = match &item.value {
            Some(ast::Literal::Str(text) | ast::Literal::Num(text)) => {
                (text.as_bytes().to_vec(), false)
            }
            Some(ast::Literal::All(text)) => (text.as_bytes().to_vec(), true),
            Some(ast::Literal::Hex(text)) => (hex_bytes(text), false),
            Some(ast::Literal::AllHex(text)) => (hex_bytes(text), true),
            Some(ast::Literal::Fig(fig)) => (vec![figurative(*fig)], true),
            None => match item.picture.as_deref().and_then(edit_mask) {
                Some(mask) => (edited_zero(&mask).into_bytes(), false),
                None => (Vec::new(), false),
            },
        };
        data.fill(b' ');
        if repeat {
            for (target, byte) in data.iter_mut().zip(text.iter().cycle()) {
                *target = *byte;
            }
        } else {
            let length = data.len().min(text.len());
            data[..length].copy_from_slice(&text[..length]);
        }
    }
}

pub(super) fn hex_bytes(text: &str) -> Vec<u8> {
    text.chars().map(|ch| ch as u8).collect()
}

pub(super) fn byte_text(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|&byte| {
            if byte.is_ascii() {
                char::from(byte)
            } else {
                char::from_u32(0xE000 + u32::from(byte)).unwrap()
            }
        })
        .collect()
}

pub(super) fn repeated_literal(literal: &ast::Literal, width: usize) -> Option<String> {
    let bytes = match literal {
        ast::Literal::Fig(fig) => vec![figurative(*fig)],
        ast::Literal::All(text) => text.as_bytes().to_vec(),
        ast::Literal::AllHex(text) => hex_bytes(text),
        _ => return None,
    };
    Some(byte_text(
        &bytes.into_iter().cycle().take(width).collect::<Vec<_>>(),
    ))
}

fn figurative(fig: ast::Fig) -> u8 {
    match fig {
        ast::Fig::Zero => b'0',
        ast::Fig::Space => b' ',
        ast::Fig::LowValue | ast::Fig::Null => 0,
        ast::Fig::HighValue => 255,
        ast::Fig::Quote => b'"',
    }
}
