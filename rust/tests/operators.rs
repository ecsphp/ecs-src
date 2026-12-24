//! Where blink, like PHP-CS-Fixer, writes invalid code or code with another
//! meaning.

use ecs_rust::fixer::Fixer;
use ecs_rust::rules::{
    BinaryOperatorSpaces, ExplicitStringVariable, NewExpressionParentheses,
    NoUnneededControlParentheses, OctalNotation, ReturnAssignment, StringLengthToEmpty, YodaStyle,
};
use ecs_rust::stream::Stream;

#[track_caller]
fn assert_fixes(f: &dyn Fixer, src: &str, want: &str) {
    let mut s = Stream::from_source(src.as_bytes());
    let changed = f.is_candidate(&s) && f.fix(&mut s);
    s.clear_empty_tokens();
    assert_eq!(String::from_utf8(s.render()).unwrap(), want);
    assert_eq!(changed, src != want);
}

#[track_caller]
fn assert_keeps(f: &dyn Fixer, src: &str) {
    assert_fixes(f, src, src);
}

#[test]
fn octal_notation_keeps_string_keys() {
    assert_keeps(&OctalNotation, r#"<?php "$a[077]"; 0; 0x17; 0.5; 019;"#);
    assert_fixes(
        &OctalNotation,
        r#"<?php "{$a[077]}"; $a[0_7];"#,
        r#"<?php "{$a[0o77]}"; $a[0o7];"#,
    );
}

#[test]
fn new_expression_parentheses_keeps_words_apart() {
    assert_fixes(
        &NewExpressionParentheses::default(),
        "<?php return(new Foo())->bar();",
        "<?php return new Foo()->bar();",
    );
    assert_fixes(
        &NewExpressionParentheses::default(),
        "<?php (int) (new Foo())->bar();",
        "<?php (int) new Foo()->bar();",
    );
}

#[test]
fn explicit_string_variable_keeps_the_meaning() {
    assert_fixes(
        &ExplicitStringVariable,
        r#"<?php "$a[07] $a[-0] $a[0] $a[-1] $a[9223372036854775808] $a[b]";"#,
        r#"<?php "{$a['07']} {$a['-0']} {$a[0]} {$a[-1]} {$a['9223372036854775808']} {$a['b']}";"#,
    );
    // "${$a}" is a variable variable
    assert_fixes(
        &ExplicitStringVariable,
        r#"<?php "$$a \$$a";"#,
        r#"<?php "\${$a} \${$a}";"#,
    );
}

#[test]
fn string_length_to_empty_keeps_the_meaning() {
    let f = StringLengthToEmpty;
    assert_fixes(
        &f,
        "<?php 0 === strlen($a)and b();",
        "<?php '' === $a and b();",
    );
    assert_fixes(&f, "<?php strlen($b,) === 0;", "<?php $b === '';");
    for src in [
        "<?php (int) strlen($a) === 0;",
        "<?php strlen(string: $a) === 0;",
        "<?php strlen(...$a) === 0;",
        "<?php true == strlen($a) > 0;",
        "<?php 0 === strlen($a) > 0;",
        "<?php strlen($a) > 0 == $b;",
    ] {
        assert_keeps(&f, src);
    }
}

#[test]
fn return_assignment_keeps_the_meaning() {
    let f = ReturnAssignment::default();
    for body in [
        "$a = b() or die(); return $a;",
        "$A = 1; return $a;",
        "try { try { b(); } catch (E) {} $a = 1; return $a; } finally { echo $a; }",
    ] {
        assert_keeps(&f, &format!("<?php function f() {{ {body} }}"));
    }
    assert_fixes(
        &f,
        "<?php function f() { $a = (b() or c()); return $a; }",
        "<?php function f() { return (b() or c()); }",
    );
}

#[test]
fn no_unneeded_control_parentheses_keeps_the_meaning() {
    let f = NoUnneededControlParentheses::default();
    for src in [
        "<?php print ($a and $b);",
        "<?php function f() { yield ($a or $b); }",
        "<?php return (1)[0];",
    ] {
        assert_keeps(&f, src);
    }
    assert_fixes(&f, "<?php return ($a and $b);", "<?php return $a and $b;");
}

#[test]
fn yoda_style_keeps_the_meaning() {
    let f = YodaStyle;
    for src in [
        "<?php $a == fn () => 1;",
        "<?php $a == function (): int { return 1; };",
        "<?php function (): int { return 1; } == 1;",
        "<?php if ($b) $a == 1 && c();",
        "<?php $a = new class {}->b() == 1;",
        "<?php $a = match ($b) { default => 'a' } . 'b' == 'ab';",
    ] {
        assert_keeps(&f, src);
    }
    assert_fixes(&f, "<?php return$a==1;", "<?php return 1==$a;");
    assert_fixes(
        &f,
        "<?php $a=='x'and b($c === null);",
        "<?php 'x'==$a and b(null === $c);",
    );
}

#[test]
fn binary_operator_spaces_keeps_types_and_unary_operators() {
    let f = BinaryOperatorSpaces::default();
    assert_keeps(
        &f,
        "<?php declare(strict_types=1); function f(A|B $a, A&B &$b): int|null { return -$a; }",
    );
    assert_fixes(
        &f,
        "<?php $a=&$b;$c  =-1-+$a|$b&$c;$d\n=1 .'a';",
        "<?php $a = &$b;$c = -1 - +$a | $b & $c;$d\n= 1 .'a';",
    );
}

#[test]
fn yoda_style_leaves_the_spread_operator_in_front() {
    assert_fixes(
        &YodaStyle,
        "<?php $a = [...$b === null ? [] : $c];\n",
        "<?php $a = [...null === $b ? [] : $c];\n",
    );
}
