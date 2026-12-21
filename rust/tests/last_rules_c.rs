//! Runs AttributesOrder and ForbiddenClasses on the fixtures of Slevomat in
//! blink's test data, with the options of its cases.json; the ".fixed.php"
//! files hold what ECS makes of them.

use std::path::Path;

use ecs_rust::fixer::Fixer;
use ecs_rust::json::Value;
use ecs_rust::rules::{AttributesOrder, ForbiddenClasses};
use ecs_rust::stream::Stream;

const SNIFFS: &[&str] = &[
    r"SlevomatCodingStandard\Sniffs\Attributes\AttributesOrderSniff",
    r"SlevomatCodingStandard\Sniffs\PHP\ForbiddenClassesSniff",
];

fn rule(sniff: &str) -> Box<dyn Fixer> {
    if sniff.ends_with("AttributesOrderSniff") {
        Box::new(AttributesOrder::default())
    } else {
        Box::new(ForbiddenClasses::default())
    }
}

fn fix(f: &dyn Fixer, src: &[u8]) -> (String, bool) {
    let mut s = Stream::from_source(src);
    let changed = f.fix(&mut s);
    s.clear_empty_tokens();
    (String::from_utf8(s.render()).unwrap(), changed)
}

#[test]
fn fixes_like_ecs() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../blink/internal/fixer/rules/testdata/slevomat");
    let cases = std::fs::read_to_string(dir.join("cases.json")).unwrap();
    let cases = Value::parse(&cases).unwrap();
    let mut count = 0;
    for case in cases.as_array().unwrap() {
        let sniff = case.get("sniff").and_then(Value::as_str).unwrap();
        if !SNIFFS.contains(&sniff) {
            continue;
        }
        let file = case.get("file").and_then(Value::as_str).unwrap();
        let mut f = rule(sniff);
        if let Some(options) = case.get("config") {
            f = f.with_config(options).expect("takes options");
        }
        let base = file.trim_end_matches(".php");
        let base = match case.get("variant").and_then(Value::as_str) {
            Some(variant) => format!("{base}.{variant}"),
            None => base.to_string(),
        };
        let src = std::fs::read(dir.join(file)).unwrap();
        // there is none when nothing changes
        let want = std::fs::read(dir.join(format!("{base}.fixed.php")));
        let want = String::from_utf8(want.unwrap_or_else(|_| src.clone())).unwrap();
        let (got, changed) = fix(f.as_ref(), &src);
        assert_eq!(got, want, "{base}");
        assert_eq!(changed, src != want.as_bytes(), "{base}");
        let (again, changed) = fix(f.as_ref(), want.as_bytes());
        assert!(!changed, "{base} is not stable");
        assert_eq!(again, want, "{base}");
        count += 1;
    }
    assert_eq!(count, 7);
}

#[track_caller]
fn assert_fixes(rule: &dyn Fixer, options: &str, src: &str, want: &str) {
    let f = rule
        .with_config(&Value::parse(options).unwrap())
        .expect("takes options");
    let (got, changed) = fix(f.as_ref(), src.as_bytes());
    assert_eq!(got, want, "{options}");
    assert_eq!(changed, src != want, "{options}");
}

#[test]
fn without_options_nothing_changes() {
    let src = "<?php\n#[B]\n#[A]\nclass Foo extends \\Bar implements \\Baz { use \\Qux; }\n";
    assert_eq!(fix(&AttributesOrder::default(), src.as_bytes()).0, src);
    assert_eq!(fix(&ForbiddenClasses::default(), src.as_bytes()).0, src);
}

#[test]
fn attributes_order_takes_only_one_order() {
    let src = "<?php\n#[B]\n#[A]\nclass Foo {}\n";
    let both = r#"{"order": ["A", "B"], "orderAlphabetically": true}"#;
    assert_fixes(&AttributesOrder::default(), both, src, src);
}

#[test]
fn attributes_order_on_one_line() {
    let src = "<?php\nnamespace App;\nuse Lib\\Attr;\n#[Z] #[Attr\\B(1)] #[\\App\\C]\nfunction foo() {}\n";
    assert_fixes(
        &AttributesOrder::default(),
        r#"{"order": ["App\\", "Lib*"]}"#,
        src,
        "<?php\nnamespace App;\nuse Lib\\Attr;\n#[Z] #[\\App\\C] #[Attr\\B(1)]\nfunction foo() {}\n",
    );
    assert_fixes(
        &AttributesOrder::default(),
        r#"{"orderAlphabetically": true}"#,
        src,
        "<?php\nnamespace App;\nuse Lib\\Attr;\n#[Attr\\B(1)] #[Z] #[\\App\\C]\nfunction foo() {}\n",
    );
}

#[test]
fn forbidden_classes_in_a_namespace() {
    let src = r#"<?php
namespace App;

use Lib\Old;

class Foo extends Old implements Bar, \Lib\Baz
{
    use Old, Qux;

    public function x()
    {
        new Old();
        Old::make();
        return new \App\Bar;
    }
}
"#;
    let options = r#"{
        "forbiddenClasses": {"Lib\\Old": "\\Lib\\Fresh", "App\\Bar": "Other"},
        "forbiddenExtends": {"\\Lib\\Old": "\\Lib\\Base"},
        "forbiddenInterfaces": {"Lib\\Baz": "\\Lib\\Qux"},
        "forbiddenTraits": {"\\App\\Qux": "\\Lib\\Trait"}
    }"#;
    assert_fixes(
        &ForbiddenClasses::default(),
        options,
        src,
        r#"<?php
namespace App;

use Lib\Old;

class Foo extends \Lib\Base implements Bar, \Lib\Qux
{
    use Old, \Lib\Trait;

    public function x()
    {
        new \Lib\Fresh();
        \Lib\Fresh::make();
        return new \Other;
    }
}
"#,
    );
}
