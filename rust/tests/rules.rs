//! Port of blink's rule tests for the fixers ported so far.

use ecs_rust::fixer::Fixer;
use ecs_rust::rules::{LowercaseKeywords, NoTrailingWhitespace, SingleBlankLineAtEof, all};
use ecs_rust::runner::fix_source;
use ecs_rust::stream::Stream;

fn apply(f: &dyn Fixer, src: &str) -> (String, bool) {
    let mut s = Stream::from_source(src.as_bytes());
    let changed = f.fix(&mut s);
    s.clear_empty_tokens();
    (String::from_utf8(s.render()).unwrap(), changed)
}

fn assert_fixes(f: &dyn Fixer, src: &str, want: &str) {
    let (got, changed) = apply(f, src);
    assert!(changed, "{} did not change {src:?}", f.name());
    assert_eq!(got, want, "{}", f.name());
}

fn assert_keeps(f: &dyn Fixer, src: &str) {
    let (got, changed) = apply(f, src);
    assert!(
        !changed && got == src,
        "{} changed {src:?} to {got:?}",
        f.name()
    );
}

#[test]
fn lowercase_keywords() {
    let f = &LowercaseKeywords;
    assert_fixes(
        f,
        "<?php FUNCTION foo() { RETURN 1; }",
        "<?php function foo() { return 1; }",
    );
    assert_keeps(f, "<?php enum E { case Default; case Match = 1; }");
    assert_keeps(
        f,
        "<?php class A {\n    public const string ARRAY = 'x';\n}",
    );
    assert_fixes(
        f,
        "<?php class A {\n    public const int PUBLIC = Modifiers::PUBLIC;\n}",
        "<?php class A {\n    public const int public = Modifiers::PUBLIC;\n}",
    );
    assert_keeps(
        f,
        "<?php class A {\n    public const int PUBLIC = Modifiers::STATIC;\n}",
    );
    assert_fixes(
        f,
        "<?php\nCLASS A {\n    USE T { foo AS PROTECTED NEW; LIST AS PRIVATE; }\n    CONST A = 1, NEW = 2;\n    CONST PUBLIC = B::PUBLIC;\n    CONST STRING DEFAULT = 'x';\n    PUBLIC FUNCTION &LIST() { RETURN [NEW STATIC, STATIC::X]; }\n}\n",
        "<?php\nclass A {\n    use T { foo as protected NEW; LIST as private; }\n    const A = 1, NEW = 2;\n    const public = B::PUBLIC;\n    const STRING DEFAULT = 'x';\n    public function &LIST() { return [new static, static::X]; }\n}\n",
    );
    assert_fixes(
        f,
        "<?php\nUSE FUNCTION Foo\\bar;\nSWITCH ($a) { DEFAULT: BREAK; }\nIF ($a): ECHO 1; ELSE: ECHO 2; ENDIF;\n",
        "<?php\nuse function Foo\\bar;\nswitch ($a) { default: break; }\nif ($a): echo 1; else: echo 2; endif;\n",
    );
    assert_fixes(
        f,
        "<?php\nfunction g() {\n    YIELD  FROM g();\n}\n",
        "<?php\nfunction g() {\n    yield  from g();\n}\n",
    );
}

#[test]
fn no_trailing_whitespace() {
    let f = &NoTrailingWhitespace;
    assert_fixes(
        f,
        "<?php $x = 1;   \n$y = 2;\t\n",
        "<?php $x = 1;\n$y = 2;\n",
    );
    assert_keeps(f, "<?php $x = 1;\n");
    // only the part before a token's first line break is trimmed
    assert_fixes(
        f,
        "<?php\nfunction f()\n{\n    $a = 1; \n        \n    $b = 2;\n}\n",
        "<?php\nfunction f()\n{\n    $a = 1;\n        \n    $b = 2;\n}\n",
    );
    assert_fixes(f, "<?php $x = 1;  ", "<?php $x = 1;");
    assert_fixes(
        f,
        "<?php $x = 1; \r\n$y = 2;\t\r$z = 3;\n",
        "<?php $x = 1;\r\n$y = 2;\r$z = 3;\n",
    );
}

#[test]
fn single_blank_line_at_eof() {
    let f = &SingleBlankLineAtEof;
    assert_fixes(f, "<?php echo 1;\n\n\n", "<?php echo 1;\n");
    assert_fixes(f, "<?php echo 1;", "<?php echo 1;\n");
    assert_keeps(f, "<?php echo 1;\n");
    assert_keeps(f, "<?php echo 1; ?>\n</html>");
    assert_keeps(f, "<?php echo 1; ?>");
}

#[test]
fn shell_exec_command_is_left_alone() {
    let cmd = "<?php\n$a = `echo STRLEN(1) TRUE a=b ECHO \"x\"   \n  next`;\n";
    for f in all() {
        assert_keeps(f.as_ref(), cmd);
    }
}

#[test]
fn all_rules_run_in_priority_order() {
    let (after, applied) = fix_source(&all(), b"<?php\nIF ($a) {   \n    RETURN 1;\n}\n\n\n");
    assert_eq!(
        String::from_utf8(after).unwrap(),
        "<?php\nif ($a) {\n    return 1;\n}\n"
    );
    assert_eq!(
        applied,
        [
            r"PhpCsFixer\Fixer\Casing\LowercaseKeywordsFixer",
            r"PhpCsFixer\Fixer\Whitespace\NoTrailingWhitespaceFixer",
            r"PhpCsFixer\Fixer\Whitespace\SingleBlankLineAtEofFixer",
        ]
    );
}
