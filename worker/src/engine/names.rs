pub fn words(raw: &str) -> Vec<String> {
    let mut out = Vec::new();
    for segment in raw.split(|ch: char| !ch.is_ascii_alphanumeric()) {
        let chars: Vec<char> = segment.chars().collect();
        let mut current = String::new();
        for (index, ch) in chars.iter().enumerate() {
            let prev = index.checked_sub(1).map(|i| chars[i]);
            let next = chars.get(index + 1).copied();
            let boundary = match prev {
                Some(p) if ch.is_ascii_uppercase() => {
                    p.is_ascii_lowercase()
                        || (p.is_ascii_uppercase() && next.is_some_and(|n| n.is_ascii_lowercase()))
                }
                _ => false,
            };
            if boundary && !current.is_empty() {
                out.push(std::mem::take(&mut current));
            }
            current.push(ch.to_ascii_lowercase());
        }
        if !current.is_empty() {
            out.push(current);
        }
    }
    out
}

fn capitalize(word: &str) -> String {
    let mut chars = word.chars();
    match chars.next() {
        Some(first) => first.to_ascii_uppercase().to_string() + chars.as_str(),
        None => String::new(),
    }
}

fn guard(name: String, fallback: &str) -> String {
    if name.is_empty() {
        fallback.to_string()
    } else if name.starts_with(|ch: char| ch.is_ascii_digit()) {
        format!("v{name}")
    } else {
        name
    }
}

pub fn camel(raw: &str) -> String {
    let parts = words(raw);
    let mut out = String::new();
    for (index, word) in parts.iter().enumerate() {
        if index == 0 {
            out.push_str(word);
        } else {
            out.push_str(&capitalize(word));
        }
    }
    guard(out, "value")
}

pub fn pascal(raw: &str) -> String {
    let out: String = words(raw).iter().map(|word| capitalize(word)).collect();
    guard(out, "Program")
}

pub fn snake(raw: &str) -> String {
    guard(words(raw).join("_"), "value")
}

pub fn upper_snake(raw: &str) -> String {
    guard(words(raw).join("_").to_ascii_uppercase(), "VALUE")
}

pub fn kebab(raw: &str) -> String {
    guard(words(raw).join("-"), "program")
}

pub fn strip_sequence(raw: &str) -> String {
    let parts: Vec<&str> = raw.split(['-', '_']).collect();
    if parts.len() > 1 && parts[0].chars().all(|ch| ch.is_ascii_digit()) {
        parts[1..].join("-")
    } else {
        raw.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_cobol_names() {
        assert_eq!(camel("WS-TOTAL-AMOUNT"), "wsTotalAmount");
        assert_eq!(snake("WS-TOTAL-AMOUNT"), "ws_total_amount");
        assert_eq!(pascal("PAYROLL-CALC"), "PayrollCalc");
        assert_eq!(upper_snake("MAX-ITEMS"), "MAX_ITEMS");
    }

    #[test]
    fn converts_pascal_names() {
        assert_eq!(camel("TotalAmount"), "totalAmount");
        assert_eq!(snake("HTTPServer"), "http_server");
        assert_eq!(upper_snake("TaxRate"), "TAX_RATE");
        assert_eq!(camel("i"), "i");
    }

    #[test]
    fn strips_paragraph_numbers() {
        assert_eq!(strip_sequence("1000-INIT"), "INIT");
        assert_eq!(strip_sequence("1000"), "1000");
        assert_eq!(camel("1000"), "v1000");
    }
}
