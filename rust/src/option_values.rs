//! Option values of an ECS config, read the way blink reads them.

use crate::json::Value;

/// The number as blink's int: a fraction is cut off.
pub fn config_number(value: &Value) -> Option<i64> {
    match value {
        Value::Number(n) => n
            .parse::<i64>()
            .ok()
            .or_else(|| n.parse::<f64>().ok().map(|f| f as i64)),
        _ => None,
    }
}

/// blink's configInt: the number of the key, def when it is none.
pub fn config_int(options: &Value, key: &str, def: i64) -> i64 {
    options.get(key).and_then(config_number).unwrap_or(def)
}

/// blink's thInt: as config_int, and a string is read as a number, 0 when it
/// is none.
pub fn config_int_or_text(options: &Value, key: &str, def: i64) -> i64 {
    match options.get(key) {
        Some(Value::String(text)) => text.trim().parse().unwrap_or(0),
        Some(value) => config_number(value).unwrap_or(def),
        None => def,
    }
}

/// The bool of the key.
pub fn config_bool(options: &Value, key: &str) -> Option<bool> {
    options.get(key).and_then(Value::as_bool)
}

/// blink's slvStringList: the trimmed strings of the list that are not empty,
/// None when the key holds no list.
pub fn string_list(options: &Value, key: &str) -> Option<Vec<String>> {
    let items = options.get(key)?.as_array()?;
    Some(
        items
            .iter()
            .filter_map(Value::as_str)
            .map(str::trim)
            .filter(|item| !item.is_empty())
            .map(str::to_string)
            .collect(),
    )
}
