//! blink.toml, the config written by hand for a project that runs the binary
//! without ECS. Its [ecs] table is read as the config of "ecs dump-config" with the same rules.

use crate::ecs_config::{self, EcsConfig};
use crate::json::Value;

/// Read from the current directory when no other config is given.
pub const FILE_NAME: &str = "blink.toml";

const KEYS: [&str; 5] = ["paths", "skip", "indent", "rules", "configured-rules"];

pub fn read(toml: &str) -> Result<EcsConfig, String> {
    let file: toml::Table = toml.parse().map_err(|e| format!("{e}"))?;
    // other tables belong to other tools
    let table = file
        .get("ecs")
        .and_then(toml::Value::as_table)
        .ok_or("no [ecs] table, add one with \"paths\" and \"rules\"")?;
    if let Some(key) = table.keys().find(|key| !KEYS.contains(&key.as_str())) {
        return Err(format!(
            "unknown key \"{key}\" in [ecs], use one of: {}",
            KEYS.join(", ")
        ));
    }

    let mut rules: Vec<(String, Value)> = strings(table, "rules")?
        .into_iter()
        .map(|class| (class, Value::Null))
        .collect();
    if let Some(configured) = table.get("configured-rules") {
        let configured = configured
            .as_table()
            .ok_or("\"configured-rules\" must be a table")?;
        for (class, options) in configured {
            if !options.is_table() {
                return Err(format!("options of \"{class}\" must be a table"));
            }
            if rules.iter().any(|(c, _)| c == class) {
                return Err(format!(
                    "rule \"{class}\" is in both \"rules\" and \"configured-rules\", keep one"
                ));
            }
            rules.push((class.clone(), value(options)));
        }
    }
    if rules.is_empty() {
        return Err("no rules, add some to \"rules\"".to_string());
    }

    let mut root = vec![
        (
            "paths".to_string(),
            Value::Array(
                strings(table, "paths")?
                    .into_iter()
                    .map(Value::String)
                    .collect(),
            ),
        ),
        (
            "skips".to_string(),
            Value::Array(
                strings(table, "skip")?
                    .into_iter()
                    .map(|path| object([("path", Value::String(path))]))
                    .collect(),
            ),
        ),
        (
            "rules".to_string(),
            Value::Array(
                rules
                    .into_iter()
                    .map(|(class, options)| {
                        object([("class", Value::String(class)), ("config", options)])
                    })
                    .collect(),
            ),
        ),
    ];
    if let Some(indent) = table.get("indent") {
        let indent = indent.as_str().ok_or("\"indent\" must be a string")?;
        root.push(("indent".to_string(), Value::String(indent.to_string())));
    }

    let config = ecs_config::from_value(&Value::Object(root))?;
    if let Some(class) = config.unsupported.first() {
        return Err(format!(
            "unknown rule \"{class}\", see \"list-checkers\" for all rules"
        ));
    }
    Ok(config)
}

fn strings(table: &toml::Table, key: &str) -> Result<Vec<String>, String> {
    let Some(items) = table.get(key) else {
        return Ok(Vec::new());
    };
    items
        .as_array()
        .and_then(|items| {
            items
                .iter()
                .map(|item| item.as_str().map(String::from))
                .collect()
        })
        .ok_or_else(|| format!("\"{key}\" must be an array of strings"))
}

fn object<const N: usize>(entries: [(&str, Value); N]) -> Value {
    Value::Object(entries.map(|(k, v)| (k.to_string(), v)).into())
}

fn value(toml: &toml::Value) -> Value {
    match toml {
        toml::Value::String(s) => Value::String(s.clone()),
        toml::Value::Integer(n) => Value::Number(n.to_string()),
        toml::Value::Float(n) => Value::Number(n.to_string()),
        toml::Value::Boolean(b) => Value::Bool(*b),
        toml::Value::Datetime(d) => Value::String(d.to_string()),
        toml::Value::Array(items) => Value::Array(items.iter().map(value).collect()),
        toml::Value::Table(entries) => {
            Value::Object(entries.iter().map(|(k, v)| (k.clone(), value(v))).collect())
        }
    }
}
