//! The options of a sniff in an ECS config, read as blink reads them.

use crate::json::Value;

/// The number under key, cut to an integer; default when it is no number.
pub fn int(options: &Value, key: &str, default: i64) -> i64 {
    match options.get(key) {
        Some(Value::Number(n)) => n.parse::<f64>().map_or(default, |n| n as i64),
        _ => default,
    }
}

/// The number under key, no less than zero.
pub fn size(options: &Value, key: &str, default: usize) -> usize {
    int(options, key, default as i64).max(0) as usize
}

/// The boolean under key; default when it is no boolean.
pub fn flag(options: &Value, key: &str, default: bool) -> bool {
    options.get(key).and_then(Value::as_bool).unwrap_or(default)
}
