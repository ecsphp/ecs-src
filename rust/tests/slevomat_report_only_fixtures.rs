//! Runs report-only sniffs on the fixtures of Slevomat in blink's test data,
//! where the ".errors" files hold the errors ECS reports for them.

use std::path::Path;

use ecs_rust::fixer::Fixer;
use ecs_rust::json::Value;
use ecs_rust::rules::*;
use ecs_rust::runner::find_errors;

/// The sniff, its ECS options, and the fixture with the name of its errors file.
fn cases() -> Vec<(Box<dyn Fixer>, &'static str, &'static str, &'static str)> {
    let enabled = r#"{"enable": true}"#;
    let modified = r#"{"enable": true, "minDigitsBeforeDecimalPoint": 7, "minDigitsAfterDecimalPoint": 6, "ignoreOctalNumbers": false}"#;
    let numbers = || Box::new(RequireNumericLiteralSeparator::default()) as Box<dyn Fixer>;
    vec![
        (
            Box::new(StrictCall),
            "{}",
            "Functions/strictCallNoErrors",
            "Functions/strictCallNoErrors",
        ),
        (
            Box::new(StrictCall),
            "{}",
            "Functions/strictCallErrors",
            "Functions/strictCallErrors",
        ),
        (
            numbers(),
            enabled,
            "Numbers/requireNumericLiteralSeparatorNoErrors",
            "Numbers/requireNumericLiteralSeparatorNoErrors",
        ),
        (
            numbers(),
            enabled,
            "Numbers/requireNumericLiteralSeparatorErrors",
            "Numbers/requireNumericLiteralSeparatorErrors",
        ),
        (
            numbers(),
            r#"{"enable": false}"#,
            "Numbers/requireNumericLiteralSeparatorErrors",
            "Numbers/requireNumericLiteralSeparatorErrors.disabled",
        ),
        (
            numbers(),
            r#"{"minDigitsAfterDecimalPoint": 1001}"#,
            "Numbers/requireNumericLiteralSeparatorErrors",
            "Numbers/requireNumericLiteralSeparatorErrors.above1000",
        ),
        (
            numbers(),
            r#"{"minDigitsAfterDecimalPoint": -1}"#,
            "Numbers/requireNumericLiteralSeparatorErrors",
            "Numbers/requireNumericLiteralSeparatorErrors.negative",
        ),
        (
            numbers(),
            modified,
            "Numbers/requireNumericLiteralSeparatorModifiedSettingsNoErrors",
            "Numbers/requireNumericLiteralSeparatorModifiedSettingsNoErrors",
        ),
        (
            numbers(),
            modified,
            "Numbers/requireNumericLiteralSeparatorModifiedSettingsErrors",
            "Numbers/requireNumericLiteralSeparatorModifiedSettingsErrors",
        ),
    ]
}

#[test]
fn reports_like_ecs() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../blink/internal/fixer/rules/testdata/slevomat");
    for (f, options, file, errors) in cases() {
        let f = f.with_config(&Value::parse(options).unwrap()).unwrap_or(f);
        let src = std::fs::read(dir.join(format!("{file}.php"))).unwrap();
        // there is none when ECS reports nothing
        let want =
            std::fs::read_to_string(dir.join(format!("{errors}.errors"))).unwrap_or_default();
        let got: String = find_errors(&[f], &src, Path::new("a.php"))
            .iter()
            .map(|e| format!("{}\t{}\t{}\n", e.line, e.checker, e.message))
            .collect();
        assert_eq!(got, want, "{errors}");
    }
}
