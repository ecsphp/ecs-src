//! PHP_CodeSniffer's Squiz, PEAR and Generic sniffs, and where they differ from
//! blink, which breaks the code there.

use ecs_rust::fixer::Fixer;
use ecs_rust::rules::{
    ArrayBracketSpacingSniff, DisallowMultipleStatementsSniff, DoubleQuoteUsageSniff,
    InlineCommentSniff, LogicalOperatorSpacingSniff, OpenTagSniff, SemicolonSpacingSniff,
};
use ecs_rust::stream::Stream;

fn assert_fixes(f: &dyn Fixer, src: &str, want: &str) {
    let mut s = Stream::from_source(src.as_bytes());
    let changed = f.is_candidate(&s) && f.fix(&mut s);
    s.clear_empty_tokens();
    assert_eq!(String::from_utf8(s.render()).unwrap(), want);
    assert_eq!(changed, src != want);
}

fn assert_keeps(f: &dyn Fixer, src: &str) {
    assert_fixes(f, src, src);
}

#[test]
fn array_bracket_spacing() {
    let f = &ArrayBracketSpacingSniff;
    assert_fixes(f, "<?php $a [ 0 ] [ 'b' ];", "<?php $a[0]['b'];");
    assert_fixes(f, "<?php $a // why\n [0];", "<?php $a // why\n[0];");
    assert_keeps(f, "<?php $a = [ 1 ]; if ($a) [ $b ] = $c; return [ 1 ];");
}

#[test]
fn double_quote_usage() {
    let f = &DoubleQuoteUsageSniff;
    assert_fixes(f, r#"<?php "a\\W\"\$c";"#, r#"<?php 'a\\W"$c';"#);
    assert_fixes(f, r#"<?php b"a";"#, "<?php b'a';");
    assert_keeps(f, r#"<?php "it's"; "\n"; "$a"; B"a";"#);
}

#[test]
fn double_quote_usage_keeps_upper_hex_escapes() {
    let f = &DoubleQuoteUsageSniff;
    assert_keeps(f, r#"<?php "\X41";"#);
    assert_fixes(f, r#"<?php "\\X41 \Xyz";"#, r#"<?php '\\X41 \Xyz';"#);
}

#[test]
fn logical_operator_spacing() {
    assert_fixes(
        &LogicalOperatorSpacingSniff,
        "<?php $a  &&$b||  $c\n    and  $d // why\n&& $e;",
        "<?php $a && $b || $c\n    and $d // why\n && $e;",
    );
}

#[test]
fn semicolon_spacing() {
    let f = &SemicolonSpacingSniff;
    assert_fixes(f, "<?php a() /* b */ ;", "<?php a(); /* b */");
    assert_fixes(f, "<?php a() // b\n  ;", "<?php a(); // b\n");
    assert_keeps(f, "<?php for ( ; $a /* b */; ) { ; ; }");
    assert_keeps(f, "<?php switch ($a) { case 1: ; }");
}

#[test]
fn disallow_multiple_statements() {
    let f = &DisallowMultipleStatementsSniff;
    assert_fixes(f, "<?php a(); b();c();", "<?php a();\nb();\nc();");
    assert_fixes(
        f,
        "<?php\r\na(); /* b */ c();",
        "<?php\r\na();\r\n/* b */ c();",
    );
    assert_keeps(
        f,
        "<?php for ($a = 1; $b; $c) { } ?> <?php a(); ?> <?php b();",
    );
    assert_keeps(f, "<?php a(); /* phpcs:ignore */ b();");
}

#[test]
fn open_tag() {
    let f = &OpenTagSniff;
    assert_fixes(f, "<?php  echo 1;", "<?php\necho 1;");
    assert_fixes(
        f,
        "<?php /* a */ echo 1;\r\n",
        "<?php\r\n/* a */ echo 1;\r\n",
    );
    assert_keeps(f, "<?php\necho 1;");
    assert_keeps(f, "<?= 1;");
    assert_keeps(f, "<?php echo 1; ?> a");
    assert_fixes(f, "<?/* a */echo 1;", "<?\n/* a */echo 1;");
}

#[test]
fn inline_comment() {
    let f = &InlineCommentSniff;
    assert_fixes(f, "<?php ## a\n#b\n", "<?php // a\n// b\n");
    assert_keeps(f, "<?php // a\n#[A]\nclass B {}");
}
