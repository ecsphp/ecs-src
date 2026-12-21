use ecs_rust::json::Value;

#[test]
fn keeps_key_order_and_number_text() {
    let v = Value::parse(r#" {"b": 1.50, "a": [true, null, "x\"\u00e9\ud83d\ude00"], "b": -2} "#)
        .unwrap();
    let Value::Object(entries) = &v else { panic!() };
    let keys: Vec<_> = entries.iter().map(|(k, _)| k.as_str()).collect();
    assert_eq!(keys, ["b", "a"]);
    assert_eq!(v.get("b"), Some(&Value::Number("-2".into())));
    assert_eq!(v.get("b").and_then(Value::as_i64), Some(-2));
    let a = v.get("a").and_then(Value::as_array).unwrap();
    assert_eq!(
        a,
        [
            Value::Bool(true),
            Value::Null,
            Value::String("x\"é😀".into())
        ]
    );
}

#[test]
fn empty_options() {
    for json in ["null", "{}", "[]"] {
        assert!(Value::parse(json).unwrap().is_empty());
    }
    assert!(!Value::parse(r#"{"a": 1}"#).unwrap().is_empty());
    assert_eq!(
        Value::parse(r#"["a", "b"]"#).unwrap().as_strings(),
        Some(vec!["a", "b"])
    );
    assert_eq!(Value::parse(r#"["a", 1]"#).unwrap().as_strings(), None);
}

#[test]
fn rejects_invalid_json() {
    for json in ["", "{", r#"{"a" 1}"#, "[1,]", r#""\x""#, "tru", "{} x"] {
        assert!(Value::parse(json).is_err(), "{json}");
    }
}
