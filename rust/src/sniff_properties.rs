//! The public properties of a sniff in an ECS config, read as blink reads them.

use crate::json::Value;

/// blink's configInt: a number cut to an integer, anything else the default.
pub fn int(options: &Value, key: &str, default: i64) -> i64 {
    match options.get(key) {
        Some(Value::Number(n)) => number(n).unwrap_or(default),
        _ => default,
    }
}

/// blink's thInt: as int, and a numeric string counts, any other string is 0.
pub fn int_or_text(options: &Value, key: &str, default: i64) -> i64 {
    match options.get(key) {
        Some(Value::String(v)) => v.trim().parse().unwrap_or(0),
        _ => int(options, key, default),
    }
}

/// An integer property that can be null: None for null, the default for a
/// missing key.
pub fn nullable_int(options: &Value, key: &str, default: Option<i64>) -> Option<i64> {
    match options.get(key) {
        None => default,
        Some(Value::Null) => None,
        Some(_) => Some(int(options, key, default.unwrap_or(0))),
    }
}

pub fn bool(options: &Value, key: &str, default: bool) -> bool {
    options.get(key).and_then(Value::as_bool).unwrap_or(default)
}

/// blink's slvStringList: the trimmed, non-empty strings of a list, None when
/// the property is no list.
pub fn strings(options: &Value, key: &str) -> Option<Vec<String>> {
    let items = options.get(key)?.as_array()?;
    let trimmed = items.iter().map(|v| v.as_str().unwrap_or_default().trim());
    Some(
        trimmed
            .filter(|v| !v.is_empty())
            .map(str::to_string)
            .collect(),
    )
}

fn number(n: &str) -> Option<i64> {
    n.parse::<i64>()
        .ok()
        .or_else(|| n.parse::<f64>().ok().map(|f| f as i64))
}
