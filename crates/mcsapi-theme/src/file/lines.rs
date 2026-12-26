//! Reading a theme file's lines into keys and values.

use super::ParseError;

#[derive(Clone, Debug, PartialEq)]
pub(super) enum Value {
    Text(String),
    Number(f64),
    Bool(bool),
}

impl Value {
    pub(super) fn describe(&self) -> &'static str {
        match self {
            Self::Text(_) => "a string",
            Self::Number(_) => "a number",
            Self::Bool(_) => "true or false",
        }
    }
}

fn parse_value(text: &str) -> Option<Value> {
    if let Some(inner) = text.strip_prefix('"') {
        let mut out = String::new();
        let mut chars = inner.chars();
        loop {
            match chars.next()? {
                '"' => break,
                '\\' => match chars.next()? {
                    '"' => out.push('"'),
                    '\\' => out.push('\\'),
                    _ => return None,
                },
                c => out.push(c),
            }
        }
        let rest = chars.as_str().trim_start();
        return (rest.is_empty() || rest.starts_with('#')).then_some(Value::Text(out));
    }
    let text = text.split_once('#').map_or(text, |(value, _)| value).trim();
    match text {
        "true" => Some(Value::Bool(true)),
        "false" => Some(Value::Bool(false)),
        _ => text
            .replace('_', "")
            .parse::<f64>()
            .ok()
            .filter(|n| n.is_finite())
            .map(Value::Number),
    }
}

fn is_key(text: &str) -> bool {
    !text.is_empty()
        && text
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
}

/// One assignment, in file order.
pub(super) struct Entry {
    pub(super) line: usize,
    pub(super) section: String,
    pub(super) key: String,
    pub(super) value: Value,
}

pub(super) fn tokenize(text: &str) -> Result<Vec<Entry>, ParseError> {
    let mut section = String::new();
    let mut entries: Vec<Entry> = Vec::new();
    for (index, raw) in text.lines().enumerate() {
        let line = index + 1;
        let error = |message: &str| ParseError {
            line,
            message: message.to_owned(),
        };
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if let Some(header) = trimmed.strip_prefix('[') {
            let header = header.split_once('#').map_or(header, |(h, _)| h).trim_end();
            let name = header
                .strip_suffix(']')
                .map(str::trim)
                .filter(|name| is_key(name))
                .ok_or_else(|| error("expected a section header like [colors]"))?;
            name.clone_into(&mut section);
            continue;
        }
        let (key, value) = trimmed
            .split_once('=')
            .ok_or_else(|| error("expected key = value"))?;
        let key = key.trim();
        if !is_key(key) {
            return Err(error("expected a key made of letters, digits, - and _"));
        }
        let value = parse_value(value.trim())
            .ok_or_else(|| error("expected a quoted string, a number, true or false"))?;
        if entries.iter().any(|e| e.section == section && e.key == key) {
            return Err(error(&format!("{} is set twice", qualified(&section, key))));
        }
        entries.push(Entry {
            line,
            section: section.clone(),
            key: key.to_owned(),
            value,
        });
    }
    Ok(entries)
}

/// A key as messages name it: with its section, if it is in one.
pub(super) fn qualified(section: &str, key: &str) -> String {
    if section.is_empty() {
        key.to_owned()
    } else {
        format!("{section}.{key}")
    }
}
