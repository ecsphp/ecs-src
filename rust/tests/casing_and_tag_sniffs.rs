//! Cases of the PHP_CodeSniffer sniffs about casing, tags and line breaks.

use ecs_rust::fixer::Fixer;
use ecs_rust::rules::{
    DisallowShortOpenTagSniff, EchoedStringsSniff, ForEachLoopDeclarationSniff, IncludingFileSniff,
    LineEndingsSniff, LowerCaseTypeSniff, LowercaseDeclarationSniff, LowercasePhpFunctionsSniff,
    ShortFormTypeKeywordsSniff, UselessParentheses,
};
use ecs_rust::stream::Stream;
use ecs_rust::token::{Kind, Token};

fn fix(f: &dyn Fixer, src: &str) -> String {
    let mut s = Stream::from_source(src.as_bytes());
    let _ = f.is_candidate(&s) && f.fix(&mut s);
    s.clear_empty_tokens();
    String::from_utf8(s.render()).unwrap()
}

fn assert_fixes(f: &dyn Fixer, src: &str, want: &str) {
    assert_eq!(fix(f, src), want);
    assert_eq!(fix(f, want), want, "a second run changes the result");
}

fn assert_keeps(f: &dyn Fixer, src: &str) {
    assert_eq!(fix(f, src), src);
}

#[test]
fn echoed_strings() {
    let f = &EchoedStringsSniff;
    assert_fixes(
        f,
        "<?php echo('a'); echo ($a) ;",
        "<?php echo 'a'; echo $a ;",
    );
    assert_keeps(f, "<?php echo($a + 1); echo ($a) . ($b); echo ($a), $b;");
}

#[test]
fn for_each_loop_declaration() {
    let f = &ForEachLoopDeclarationSniff::default();
    assert_fixes(
        f,
        "<?php foreach ( $a  AS $k=>$v ) {}",
        "<?php foreach ($a as $k => $v) {}",
    );
    assert_fixes(
        f,
        "<?php foreach ([1]as$a) {}",
        "<?php foreach ([1] as $a) {}",
    );
    assert_keeps(f, "<?php foreach (a('AS', ['b'=>1]) as [$c, $d]) {}");
}

#[test]
fn including_file() {
    let f = &IncludingFileSniff;
    assert_fixes(
        f,
        "<?php include('a.php'); include_once 'b.php';",
        "<?php require 'a.php'; require_once 'b.php';",
    );
    assert_fixes(
        f,
        "<?php if ($a) { require('a.php'); } $b = require 'b.php';",
        "<?php if ($a) { include 'a.php'; } $b = include 'b.php';",
    );
}

#[test]
fn line_endings() {
    let f = &LineEndingsSniff::default();
    assert_fixes(f, "<?php\r\n$a;\r\n\r\n$b;", "<?php\n$a;\n\n$b;\n");
    assert_keeps(f, "<?php\n$a;\r\n");
}

#[test]
fn lower_case_type() {
    let f = &LowerCaseTypeSniff;
    assert_fixes(
        f,
        "<?php function a(Int|NULL &$b, STRING ...$c): ?VOID { return (STRING) (INT) $b; }",
        "<?php function a(int|null &$b, string ...$c): ?void { return (string) (int) $b; }",
    );
    assert_fixes(
        f,
        "<?php class A { const INT B = INT; public static ?Array $c; }",
        "<?php class A { const int B = INT; public static ?array $c; }",
    );
    assert_keeps(f, "<?php function a(\\Foo\\Int $b, Foo $c) {}");
}

#[test]
fn lowercase_php_functions() {
    let f = &LowercasePhpFunctionsSniff;
    assert_fixes(
        f,
        "<?php use function StrLen; STRLEN($a) . \\Count($b);",
        "<?php use function strlen; strlen($a) . \\count($b);",
    );
    assert_keeps(
        f,
        "<?php $a->Count(); A::Count(); new Date(); A\\StrLen(1); function &Count() {}",
    );
}

#[test]
fn keywords_and_tags() {
    assert_fixes(
        &LowercaseDeclarationSniff,
        "<?php IF ($a) {} ElseIf ($b) {} $c->IF;",
        "<?php if ($a) {} elseif ($b) {} $c->IF;",
    );
    assert_fixes(
        &ShortFormTypeKeywordsSniff,
        "<?php (boolean) $a . ( Integer ) $b . (INT) $c;",
        "<?php (bool) $a . ( int ) $b . (INT) $c;",
    );
    assert_fixes(&DisallowShortOpenTagSniff, "<?=$a ?>", "<?php echo $a ?>");
}

#[test]
fn keeps_split_whitespace_when_nothing_changes() {
    let mut s = Stream::from_source(b"<?php $a; $b;");
    let at = s.next_punct(0, &[b";"]).unwrap() + 1;
    s.insert_at(at, Token::new(Kind::Whitespace, b"\n"));
    let len = s.len();
    assert!(!UselessParentheses::default().fix(&mut s));
    assert_eq!(s.len(), len);
}
