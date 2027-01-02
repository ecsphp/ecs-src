//! Runs rules on the cases of their PHP-CS-Fixer tests. The expected output is what
//! PHP-CS-Fixer makes of them, see bin/php-cs-fixer-fixtures.php.
//!
//! RULE=ColonSpace cargo test --test php_cs_fixer_fixtures runs a single one.

use std::fs;
use std::path::Path;

use ecs_rust::json::Value;
use ecs_rust::rules;
use ecs_rust::runner::fix_source_of;

#[test]
fn fixes_like_php_cs_fixer() {
    let only = std::env::var("RULE").unwrap_or_default();
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/php-cs-fixer");
    let mut count = 0;
    let mut wrong = Vec::new();
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        let rule = path.file_stem().unwrap().to_str().unwrap();
        if !rule.contains(&only) {
            continue;
        }
        let class = format!(r"PhpCsFixer\Fixer\{}Fixer", rule.replace('.', r"\"));
        let cases = Value::parse(&fs::read_to_string(&path).unwrap()).unwrap();
        for (i, case) in cases.as_array().unwrap().iter().enumerate() {
            let text = |key: &str| case.get(key).and_then(Value::as_str).unwrap();
            let mut fixer = rules::all()
                .into_iter()
                .find(|f| f.name() == class)
                .expect("is a rule");
            let options = case.get("options").unwrap();
            if !options.is_empty() {
                let (configured, unread) = options.unread_keys(|o| fixer.with_config(o));
                assert!(unread.is_empty(), "{class} does not read {unread:?}");
                fixer = configured.expect("takes options");
            }
            let indent = match text("indent") {
                "\t" => "\t",
                "  " => "  ",
                _ => "    ",
            };
            let input = text("input");
            let (fixed, _) =
                fix_source_of(&[fixer], input.as_bytes(), Path::new("/app/a.php"), indent);
            let fixed = String::from_utf8(fixed).unwrap();
            count += 1;
            if fixed != text("expected") {
                wrong.push(format!(
                    "=== {rule} #{i}\n--- input\n{input}\n--- expected\n{}\n--- got\n{fixed}",
                    text("expected")
                ));
            }
        }
    }
    assert!(count > 0, "no cases for {only:?}");
    assert!(
        wrong.is_empty(),
        "{} of {count} cases differ\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}
