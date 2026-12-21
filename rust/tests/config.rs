use ecs_rust::config::{default_fixers, fixers};

fn names(json: &str) -> Vec<&'static str> {
    fixers(json).unwrap().iter().map(|f| f.name()).collect()
}

fn error(json: &str) -> String {
    fixers(json).err().expect("the config is not valid")
}

#[test]
fn runs_only_the_listed_rules_in_priority_order() {
    let json = r#" { "rules" : [
        "PhpCsFixer\\Fixer\\Operator\\LogicalOperatorsFixer",
        "PhpCsFixer\\Fixer\\Strict\\StrictComparisonFixer"
    ] } "#;
    assert_eq!(
        names(json),
        [
            r"PhpCsFixer\Fixer\Strict\StrictComparisonFixer",
            r"PhpCsFixer\Fixer\Operator\LogicalOperatorsFixer",
        ]
    );
    assert!(names(r#"{"rules": []}"#).is_empty());
}

#[test]
fn rejects_what_it_would_ignore() {
    assert_eq!(error(r#"{"rules": ["Foo"]}"#), "unknown rule \"Foo\"");
    let skip = "\"skip\" is not supported, only \"rules\"";
    assert_eq!(error(r#"{"skip": []}"#), skip);
    assert_eq!(error(r#"{"rules": [], "skip": []}"#), skip);
    for json in [
        "",
        "[]",
        r#"{"rules": ["#,
        r#"{"rules": ["a" "b"]}"#,
        r#"{"rules": []} x"#,
    ] {
        error(json);
    }
}

#[test]
fn risky_rules_need_a_config() {
    assert!(default_fixers().iter().all(|f| !f.is_risky()));
    assert!(!default_fixers().is_empty());
}

#[test]
fn deprecated_names_run_as_their_successor() {
    let json = r#"{"rules": ["PhpCsFixer\\Fixer\\Operator\\NewWithBracesFixer"]}"#;
    assert_eq!(
        names(json),
        [r"PhpCsFixer\Fixer\Operator\NewWithParenthesesFixer"]
    );
    let both = r#"{"rules": [
        "PhpCsFixer\\Fixer\\Operator\\NewWithBracesFixer",
        "PhpCsFixer\\Fixer\\Operator\\NewWithParenthesesFixer"
    ]}"#;
    assert_eq!(
        names(both),
        [r"PhpCsFixer\Fixer\Operator\NewWithParenthesesFixer"]
    );
}
