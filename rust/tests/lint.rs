use std::path::Path;

use ecs_rust::lint::lint_fixed;

const VALID: &[u8] = b"<?php\n$a = 1;\n";
const BROKEN: &[u8] = b"<?php\n$a = ;\n";

#[test]
fn reports_only_code_the_rules_broke() {
    let php = Path::new("php");

    let error = lint_fixed(php, VALID, BROKEN, &["FooFixer"]).unwrap();
    assert_eq!(error.line, 2);
    assert!(error.message.contains("FooFixer"));

    assert!(lint_fixed(php, VALID, VALID, &[]).is_none());
    assert!(lint_fixed(php, BROKEN, BROKEN, &[]).is_none());
}
