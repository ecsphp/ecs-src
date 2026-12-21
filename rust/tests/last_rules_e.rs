use ecs_rust::fixer::Fixer;
use ecs_rust::json::Value;
use ecs_rust::rules::{DNFTypeHintFormat, UnionTypeHintFormat};
use ecs_rust::stream::Stream;

#[track_caller]
fn assert_fixes(rule: &dyn Fixer, options: &str, src: &str, want: &str) {
    let options = Value::parse(options).unwrap();
    let f = rule.with_config(&options).unwrap();
    let mut s = Stream::from_source(src.as_bytes());
    let changed = f.fix(&mut s);
    s.clear_empty_tokens();
    assert_eq!(String::from_utf8(s.render()).unwrap(), want);
    assert_eq!(changed, src != want);
}

#[test]
fn format_sniffs_change_nothing_without_options() {
    for rule in [
        &UnionTypeHintFormat::default() as &dyn Fixer,
        &DNFTypeHintFormat::default(),
    ] {
        let mut s =
            Stream::from_source(b"<?php\nfunction foo(int | null $a, ?int $b): null|int {}\n");
        assert!(!rule.fix(&mut s));
    }
}

#[test]
fn union_without_spaces() {
    assert_fixes(
        &UnionTypeHintFormat::default(),
        r#"{"withSpaces": "no"}"#,
        "<?php\nclass A {\n    public int | null $a;\n    public function foo(int| string $x): int |false {}\n}\n",
        "<?php\nclass A {\n    public int|null $a;\n    public function foo(int|string $x): int|false {}\n}\n",
    );
}

#[test]
fn union_with_spaces() {
    assert_fixes(
        &UnionTypeHintFormat::default(),
        r#"{"withSpaces": "yes"}"#,
        "<?php\nfunction foo(int|string $x, ?int $y): int|false {}\n$f = fn (int|null $q): int|null => 1;\n",
        "<?php\nfunction foo(int | string $x, ?int $y): int | false {}\n$f = fn (int | null $q): int | null => 1;\n",
    );
}

#[test]
fn union_short_nullable() {
    assert_fixes(
        &UnionTypeHintFormat::default(),
        r#"{"shortNullable": "yes"}"#,
        "<?php\nfunction foo(int|null $x, null|Foo $y, int|string|null $z): null|int {}\n",
        "<?php\nfunction foo(?int $x, ?Foo $y, int|string|null $z): ?int {}\n",
    );
}

#[test]
fn union_long_nullable() {
    assert_fixes(
        &UnionTypeHintFormat::default(),
        r#"{"shortNullable": "no"}"#,
        "<?php\nclass A {\n    private ?string $b;\n    public function foo(?int $x): ? Foo {}\n}\n",
        "<?php\nclass A {\n    private string|null $b;\n    public function foo(int|null $x): Foo|null {}\n}\n",
    );
}

#[test]
fn union_null_first() {
    assert_fixes(
        &UnionTypeHintFormat::default(),
        r#"{"nullPosition": "first"}"#,
        "<?php\nfunction foo(int|string|null $x, ?int $y): int|null {}\n",
        "<?php\nfunction foo(null|int|string $x, ?int $y): null|int {}\n",
    );
}

#[test]
fn union_null_last() {
    assert_fixes(
        &UnionTypeHintFormat::default(),
        r#"{"nullPosition": "last", "shortNullable": "no"}"#,
        "<?php\nfunction foo(null|int $x, ?int $y): null|int|string {}\n",
        "<?php\nfunction foo(int|null $x, int|null $y): int|string|null {}\n",
    );
}

#[test]
fn union_disabled() {
    assert_fixes(
        &UnionTypeHintFormat::default(),
        r#"{"enable": false, "withSpaces": "no"}"#,
        "<?php\nfunction foo(int | string $x) {}\n",
        "<?php\nfunction foo(int | string $x) {}\n",
    );
}

#[test]
fn dnf_without_spaces() {
    assert_fixes(
        &DNFTypeHintFormat::default(),
        r#"{"withSpacesAroundOperators": "no", "withSpacesInsideParentheses": "no"}"#,
        "<?php\nclass A {\n    public function foo(( A & B ) | null $x, A | B $y): ( A&B )|C {}\n}\n",
        "<?php\nclass A {\n    public function foo((A&B)|null $x, A|B $y): (A&B)|C {}\n}\n",
    );
}

#[test]
fn dnf_with_spaces() {
    assert_fixes(
        &DNFTypeHintFormat::default(),
        r#"{"withSpacesAroundOperators": "yes", "withSpacesInsideParentheses": "yes"}"#,
        "<?php\nfunction foo((A&B)|null $x, A&B $y): (A&B)|C {}\n",
        "<?php\nfunction foo(( A & B ) | null $x, A & B $y): ( A & B ) | C {}\n",
    );
}

#[test]
fn dnf_short_nullable_and_null_first() {
    assert_fixes(
        &DNFTypeHintFormat::default(),
        r#"{"shortNullable": "yes", "nullPosition": "first"}"#,
        "<?php\nfunction foo(int|null $x, (A&B)|null $y, int|string|null $z) {}\n",
        "<?php\nfunction foo(?int $x, (A&B)|null $y, null|int|string $z) {}\n",
    );
}

#[test]
fn dnf_doc_comment_spaces_and_null() {
    assert_fixes(
        &DNFTypeHintFormat::default(),
        r#"{"enableForDocComments": true, "withSpacesAroundOperators": "yes", "shortNullable": "no", "nullPosition": "first"}"#,
        "<?php\n/**\n * @param int|string $a\n * @param ?Foo $b\n * @param A&B $c\n * @return int|null\n */\nfunction bar($a, $b, $c) {}\n",
        "<?php\n/**\n * @param int | string $a\n * @param null | Foo $b\n * @param A&B $c\n * @return int|null\n */\nfunction bar($a, $b, $c) {}\n",
    );
}

#[test]
fn dnf_doc_comment_parentheses_and_short_nullable() {
    assert_fixes(
        &DNFTypeHintFormat::default(),
        r#"{"enableForDocComments": true, "withSpacesInsideParentheses": "yes", "shortNullable": "yes"}"#,
        "<?php\n/**\n * @param (A&B)|null $a\n * @param int|null $b\n * @param null|Foo $c\n */\nfunction bar($a, $b, $c) {}\n",
        "<?php\n/**\n * @param ( A&B )|null $a\n * @param ?int $b\n * @param null|Foo $c\n */\nfunction bar($a, $b, $c) {}\n",
    );
}

#[test]
fn dnf_doc_comment_without_spaces() {
    assert_fixes(
        &DNFTypeHintFormat::default(),
        r#"{"enableForDocComments": true, "withSpacesAroundOperators": "no", "withSpacesInsideParentheses": "no", "nullPosition": "last"}"#,
        "<?php\n/**\n * @param ( A & B ) | null $a\n * @return null|int|string\n */\nfunction bar($a) {}\n",
        "<?php\n/**\n * @param ( A&B )|null $a\n * @return null|int|string\n */\nfunction bar($a) {}\n",
    );
}
