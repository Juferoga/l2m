pub(super) const STORAGE: &str = r#"fn _cobol_memory(hex: &str) -> Vec<u8> {
    hex.as_bytes().chunks_exact(2)
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect()
}

fn _cobol_bytes(text: &str) -> Vec<u8> {
    let mut bytes = Vec::new();
    for ch in text.chars() {
        if ('\u{e080}'..='\u{e0ff}').contains(&ch) {
            bytes.push((u32::from(ch) - 0xe000) as u8);
        } else {
            bytes.extend_from_slice(ch.encode_utf8(&mut [0; 4]).as_bytes());
        }
    }
    bytes
}

fn _cobol_text(data: &[u8]) -> String {
    data.iter().map(|&byte| {
        if byte.is_ascii() { char::from(byte) } else { char::from_u32(0xe000 + u32::from(byte)).unwrap() }
    }).collect()
}

fn _cobol_write_text(text: &str, data: &mut [u8]) {
    data.fill(b' ');
    let text = _cobol_bytes(text);
    let size = text.len().min(data.len());
    data[..size].copy_from_slice(&text[..size]);
}

fn _cobol_display_digits<'a>(data: &'a [u8], mode: &str) -> (std::borrow::Cow<'a, [u8]>, bool) {
    let leading = mode.starts_with("leading");
    let at = if leading { 0 } else { data.len().saturating_sub(1) };
    if mode.ends_with("separate") {
        let digits = if leading { &data[1..] } else { &data[..at] };
        return (digits.into(), data[at] == b'-');
    }
    if mode.ends_with("overpunch") && (b'p'..=b'y').contains(&data[at]) {
        let mut digits = data.to_vec();
        digits[at] -= 64;
        return (digits.into(), true);
    }
    (data.into(), false)
}

fn _cobol_number(data: &[u8], mode: &str, signed: bool) -> i128 {
    if mode == "binary" {
        let initial = if signed && data[0] >= 128 { -1 } else { 0 };
        return data.iter().fold(initial, |value, byte| value * 256 + i128::from(*byte));
    }
    if mode == "packed" {
        let (last, rest) = data.split_last().unwrap();
        let value = rest.iter().fold(0, |value, byte| {
            value * 100 + i128::from(byte >> 4) * 10 + i128::from(byte & 15)
        }) * 10 + i128::from(last >> 4);
        return if signed && last & 15 == 13 { -value } else { value };
    }
    let (text, negative) = _cobol_display_digits(data, mode);
    let value = text.iter().fold(0, |value, byte| value * 10 + i128::from(byte & 15));
    if negative { -value } else { value }
}

fn _cobol_write_number(value: i128, data: &mut [u8], mode: &str, digits: usize, signed: bool) {
    let magnitude = value.unsigned_abs() % 10u128.pow(digits as u32);
    let negative = signed && value < 0 && magnitude != 0;
    if mode == "binary" {
        let raw = if negative { -(magnitude as i128) } else { magnitude as i128 };
        data.copy_from_slice(&raw.to_be_bytes()[16 - data.len()..]);
        return;
    }
    if mode == "packed" {
        let width = data.len() * 2 - 1;
        let text = format!("{magnitude:0width$}");
        let mut nibbles = text.bytes().map(|byte| byte - b'0')
            .chain(std::iter::once(if negative { 13 } else if signed { 12 } else { 15 }));
        for byte in data {
            *byte = (nibbles.next().unwrap() << 4) | nibbles.next().unwrap();
        }
        return;
    }
    let text = format!("{magnitude:0digits$}");
    let leading = mode.starts_with("leading");
    let at = if leading { 0 } else { data.len() - 1 };
    if mode.ends_with("separate") {
        let raw = if leading { &mut data[1..] } else { &mut data[..at] };
        raw.copy_from_slice(text.as_bytes());
        data[at] = if negative { b'-' } else { b'+' };
    } else {
        data.copy_from_slice(text.as_bytes());
        if mode.ends_with("overpunch") && negative {
            data[at] += 64;
        }
    }
}

fn _cobol_display(data: &[u8], mode: &str, digits: usize, scale: usize, signed: bool) -> String {
    let (mut text, negative) = if matches!(mode, "binary" | "packed") {
        let value = _cobol_number(data, mode, signed);
        let negative = value < 0 || (mode == "packed" && signed && data[data.len() - 1] & 15 == 13);
        let magnitude = value.unsigned_abs() % 10u128.pow(digits as u32);
        (format!("{magnitude:0digits$}"), negative)
    } else {
        let (text, negative) = _cobol_display_digits(data, mode);
        (_cobol_text(&text), negative)
    };
    if scale != 0 {
        let point = text.char_indices().nth(digits - scale).unwrap().0;
        text.insert(point, '.');
    }
    if signed {
        text.insert(0, if negative { '-' } else { '+' });
    }
    text
}

fn _cobol_numeric(data: &[u8], mode: &str, digits: usize, signed: bool) -> bool {
    if mode == "binary" {
        return true;
    }
    if mode == "packed" {
        let sign = data[data.len() - 1] & 15;
        let valid_sign = if signed { matches!(sign, 12 | 13) } else { sign == 15 };
        let padding = data.len() * 2 - 1 - digits;
        return valid_sign && data.iter().flat_map(|byte| [byte >> 4, byte & 15])
            .take(data.len() * 2 - 1).enumerate()
            .all(|(index, digit)| if index < padding { digit == 0 } else { digit < 10 });
    }
    if mode.ends_with("separate") && !matches!(data[if mode.starts_with("leading") { 0 } else { data.len() - 1 }], b'+' | b'-') {
        return false;
    }
    let (text, _) = _cobol_display_digits(data, mode);
    text.iter().all(u8::is_ascii_digit)
}

fn _cobol_print(text: &str) {
    use std::io::Write;
    let mut out = std::io::stdout().lock();
    out.write_all(&_cobol_bytes(text)).unwrap();
    out.write_all(b"\n").unwrap();
}"#;
