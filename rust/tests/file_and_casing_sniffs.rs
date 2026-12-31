//! Cases where the file and casing sniffs differ from blink, which breaks the
//! code there, and cases that blink has no test for.

use ecs_rust::fixer::Fixer;
use ecs_rust::rules::{
    DisallowLongArraySyntaxSniff, DisallowTabIndentSniff, EndFileNewlineSniff,
    LowerCaseConstantSniff, LowerCaseKeywordSniff, LowercaseClassKeywordsSniff,
    LowercaseFunctionKeywordsSniff, Psr2ClosingTagSniff, Psr2EndFileNewlineSniff,
    SpaceAfterCastSniff, SuperfluousWhitespaceSniff,
};
use ecs_rust::stream::Stream;

fn fix(f: &dyn Fixer, src: &str) -> String {
    let mut s = Stream::from_source(src.as_bytes());
    let changed = f.is_candidate(&s) && f.fix(&mut s);
    s.clear_empty_tokens();
    let out = String::from_utf8(s.render()).unwrap();
    assert_eq!(changed, out != src, "{src:?}");
    out
}

fn assert_kept(f: &dyn Fixer, sources: &[&str]) {
    for src in sources {
        assert_eq!(fix(f, src), *src);
    }
}

#[test]
fn case_sensitive_names_keep_their_case() {
    let names = [
        "<?php class A { const A = 1, EXIT = 2; const PUBLIC = B::PUBLIC; const FINAL = B::FINAL; }",
        "<?php enum E { case Exit; case Null; case Final; }",
        "<?php f(EXIT: 1, SELF: 2, NULL: 3, TRUE: 4);",
        "<?php class A { const A = 1, NULL = 2; }",
        "<?php echo \"$a[SELF] $a[TRUE]$b[NULL]{$c}$a[EXIT]} {$c}$a[TRUE]}\";",
        "<?php echo <<<A\n$a[SELF] $a[TRUE]\nA;\n",
    ];
    assert_kept(&LowerCaseKeywordSniff, &names);
    assert_kept(&LowerCaseConstantSniff, &names);
    assert_kept(&LowercaseClassKeywordsSniff, &names);
    assert_kept(&LowercaseFunctionKeywordsSniff, &names);
}

#[test]
fn lowercases_keywords() {
    assert_eq!(
        fix(
            &LowerCaseKeywordSniff,
            "<?php ForEach ($a As $b) { Yield /* Why */ From ARRAY(1); EXIT(SELF::A); $o->EXIT(); } function f(Array $a) {}"
        ),
        "<?php foreach ($a as $b) { yield /* Why */ from array(1); exit(self::A); $o->EXIT(); } function f(Array $a) {}"
    );
}

#[test]
fn lowercases_constants_outside_types() {
    assert_eq!(
        fix(
            &LowerCaseConstantSniff,
            "<?php class A { public NULL|B $a = NULL; const NULL|B C = NULL; function f(NULL|B $a = [NULL, TRUE]): NULL|B { return \"{$a[TRUE]}\" ?: \\FALSE; } } fn (): NULL|A => NULL;"
        ),
        "<?php class A { public NULL|B $a = null; const NULL|B C = null; function f(NULL|B $a = [null, true]): NULL|B { return \"{$a[true]}\" ?: \\false; } } fn (): NULL|A => null;"
    );
}

#[test]
fn closing_tag_of_an_expression_becomes_a_semicolon() {
    let f = &Psr2ClosingTagSniff;
    for code in [
        "$a = function () {}",
        "$a = function &() use ($b) {}",
        "$a = new class {}",
        "$a = match (1) { 1 => 2 }",
        "echo $a->{'b'}",
        "use A\\{B}",
        "echo 1",
    ] {
        assert_eq!(
            fix(f, &format!("<?php {code} ?>\n")),
            format!("<?php {code}; \n")
        );
    }
    for code in ["if ($a) {}", "function f() {}", "class A {}", "{}", "f();"] {
        assert_eq!(
            fix(f, &format!("<?php {code} ?>\n")),
            format!("<?php {code} \n")
        );
    }
    assert_kept(f, &["<?php a() ?>\n<p>", "<?= $a ?>\n", "<?php a();\n"]);
}

#[test]
fn file_ends_after_a_whole_character() {
    let f = &Psr2EndFileNewlineSniff;
    assert_eq!(fix(f, "<?php // \u{e9}\n\n\n"), "<?php // \u{e9}\n");
    assert_eq!(fix(f, "<?php a();"), "<?php a();\n");
    assert_kept(f, &["<?php a();\n", "<?php a(); ?>\n<p>", "a"]);
}

#[test]
fn file_ends_with_its_own_line_break() {
    let f = &EndFileNewlineSniff;
    assert_eq!(fix(f, "<?php\r\na();"), "<?php\r\na();\r\n");
    assert_kept(f, &["<?php a();\n\n", "a"]);
}

#[test]
fn tabs_reach_the_next_tab_stop() {
    let f = &DisallowTabIndentSniff;
    assert_eq!(
        fix(f, "<p>\t</p><?php\n\t$a\t= '\t'; /* \u{e9}\tb */\n"),
        "<p> </p><?php\n    $a  = '\t'; /* \u{e9} b */\n"
    );
    // PHP_CodeSniffer keeps these
    assert_kept(f, &["<?php /*\n *\tb\n */"]);
}

#[test]
fn superfluous_whitespace() {
    let f = &SuperfluousWhitespaceSniff::default();
    assert_eq!(
        fix(
            f,
            "\n <?php // a \n\n\n\nfunction f() {\n\n\n\n  a(); \n} ?>\n\n "
        ),
        "<?php // a\n\n\n\nfunction f() {\n\n  a();\n} ?>\n"
    );
    assert_kept(
        f,
        &["<?php // phpcs:ignore \nfunction f() { new class {\n\n\n\npublic $a; }; }"],
    );
}

#[test]
fn long_array_keeps_its_comment() {
    assert_eq!(
        fix(
            &DisallowLongArraySyntaxSniff,
            "<?php $a = array /* b */ (1, array(2)); function f(array $a) {}"
        ),
        "<?php $a =  /* b */ [1, [2]]; function f(array $a) {}"
    );
}

#[test]
fn one_space_after_cast() {
    assert_eq!(
        fix(
            &SpaceAfterCastSniff::default(),
            "<?php (int)$a; ( int )  $a; (void)\nf(); (int)/* b */$a; if ($a) (bool)$a;"
        ),
        "<?php (int) $a; ( int ) $a; (void) f(); (int)/* b */$a; if ($a) (bool) $a;"
    );
}

#[test]
fn constant_before_a_qualified_name_on_the_next_line() {
    assert_eq!(
        fix(
            &LowerCaseConstantSniff,
            "<?php f(TRUE\n, \\A::B) ?: NULL\n\\A;"
        ),
        "<?php f(true\n, \\A::B) ?: null\n\\A;"
    );
}
