//! Cases of the sniffs about conditions, parentheses and the lines around
//! statements, also where they differ from blink, which breaks the code there.

use ecs_rust::fixer::Fixer;
use ecs_rust::rules::{
    BlockControlStructureSpacing, CatchExceptionsOrder, ConcatenationSpacing, InlineIfDeclaration,
    JumpStatementsSpacing, MultiLineArrayEndBracketPlacement, RequireConstructorPropertyPromotion,
    RequireMultiLineCondition, RequireTernaryOperator, UselessParentheses,
};
use ecs_rust::stream::Stream;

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
fn concatenation_spacing() {
    let f = &ConcatenationSpacing::default();
    assert_fixes(f, "<?php $a . 'b' .\n    $c;", "<?php $a.'b'.$c;");
    assert_fixes(f, "<?php $a = 1 . 2 . 'b';", "<?php $a = (1).(2).'b';");
    assert_fixes(f, "<?php $a // b\n    . 'c';", "<?php $a // b\n.'c';");
    assert_fixes(
        f,
        "<?php $a = <<<A\nb\nA . $b;",
        "<?php $a = <<<A\nb\nA .$b;",
    );
}

#[test]
fn inline_if_declaration() {
    let f = &InlineIfDeclaration;
    assert_fixes(f, "<?php $a = $b?1:2;", "<?php $a = $b ? 1 : 2;");
    assert_fixes(f, "<?php $a = $b  ? : 2;", "<?php $a = $b ?: 2;");
    assert_fixes(
        f,
        "<?php a($b?1:($c?2:3));",
        "<?php a($b ? 1 : ($c ? 2 : 3));",
    );
    assert_keeps(f, "<?php $a = $b?1\n    :2;");
    assert_keeps(f, "<?php function a(?int $b): ?int {}");
}

#[test]
fn multi_line_array_end_bracket_placement() {
    let f = &MultiLineArrayEndBracketPlacement;
    assert_fixes(
        f,
        "<?php $a = [['b',\n    'c'],\n];",
        "<?php $a = [\n['b',\n    'c'],\n];",
    );
    assert_fixes(
        f,
        "<?php array(array(1\n)\n);",
        "<?php array(\narray(1\n)\n);",
    );
    assert_keeps(f, "<?php $a = [[\n    'b',\n]];");
    assert_keeps(f, "<?php $a[[1][0]\n];");
}

#[test]
fn catch_exceptions_order() {
    let f = &CatchExceptionsOrder;
    assert_fixes(
        f,
        "<?php try {} catch (\\B | A\\C | A $e) {}",
        "<?php try {} catch (A | A\\C | \\B $e) {}",
    );
    assert_keeps(f, "<?php try {} catch (a | B $e) {}");
}

#[test]
fn require_ternary_operator() {
    let f = &RequireTernaryOperator;
    assert_fixes(
        f,
        "<?php\nif ($a) {\n    return 1;\n} else {\n    return 2;\n}",
        "<?php\nreturn $a ? 1 : 2;",
    );
    assert_fixes(
        f,
        "<?php if($a) { $b->c = 1; } else { $b->c = 2; }",
        "<?php $b->c = $a ? 1 : 2;",
    );
    // the ternary would belong to the assignment or the other ternary
    assert_fixes(
        f,
        "<?php if ($a = b()) { return 1; } else { return 2; }",
        "<?php return ($a = b()) ? 1 : 2;",
    );
    assert_fixes(
        f,
        "<?php if ($a ? $b : $c) { return 1; } else { return 2; }",
        "<?php return ($a ? $b : $c) ? 1 : 2;",
    );
    for src in [
        "<?php if ($a) { return; } else { return; }",
        "<?php if ($a) { $b = 1; } else { $c = 2; }",
        "<?php if ($a) { $b = &$c; } else { $b = &$d; }",
        "<?php if ($a and $b) { return 1; } else { return 2; }",
        "<?php if ($a) { $b = 1; } else { $b = $c and $d; }",
        "<?php if ($a) { return 1; } else { return $b ? 2 : 3; }",
        "<?php if ($a) { /* b */ return 1; } else { return 2; }",
    ] {
        assert_keeps(f, src);
    }
}

#[test]
fn require_multi_line_condition() {
    let f = &RequireMultiLineCondition;
    let [a, b, c] = ["a", "b", "c"].map(|name| format!("${}", name.repeat(40)));
    assert_fixes(
        f,
        &format!("<?php\nif ({a} && ({b} || {c})) {{\n}}"),
        &format!("<?php\nif (\n\t{a}\n\t&& (\n\t\t{b}\n\t\t|| {c}\n\t)\n) {{\n}}"),
    );
    assert_keeps(f, &format!("<?php\nif ({a} && {b}) {{\n}}"));
    assert_keeps(f, &format!("<?php\nif (foo({a}, {b}, {c})) {{\n}}"));
}

#[test]
fn useless_parentheses() {
    let f = &UselessParentheses::default();
    for (src, want) in [
        ("$a = ($b);", "$a = $b;"),
        ("return($a);", "return$a;"),
        // the words would become one
        ("return(a());", "return a();"),
        ("$a = ($b['c']) ? 1 : 2;", "$a = $b['c'] ? 1 : 2;"),
        ("$a = ($b === 1) ? 1 : 2;", "$a = $b === 1 ? 1 : 2;"),
        ("switch ($a) { case (1): }", "switch ($a) { case 1: }"),
        ("a(('b'));", "a('b');"),
        ("$a = ($b + $c * 2);", "$a = $b + $c * 2;"),
        ("$a = $b . ($c . 'd');", "$a = $b . $c . 'd';"),
        ("$a = [(new A)];", "$a = [new A];"),
        ("$a = (0 === b($c));", "$a = 0 === b($c);"),
        ("($a)->b();", "$a->b();"),
    ] {
        assert_fixes(f, &format!("<?php {src}"), &format!("<?php {want}"));
    }
    for src in [
        "$a = ($b + $c) * 2;",
        "$a = $b - ($c + $d);",
        "(new A)->b();",
        "$a = (function () {})();",
        "foo($a);",
        "$a = (int) ($b);",
        // another meaning without them
        "$a = ((array) b($c))[0];",
        "$a = ($b ** $c) ** 2;",
        "$a = ($b . 'c')[0];",
        "$a = @($b / $c);",
        "$a = 'b' . ($c === 1) ? 1 : 2;",
        "$a = ($b .= 'c') ? 1 : 2;",
        "$a = 1 + (+$b);",
        "$a = 1 << ($b . $c);",
        "$a = $b ? 1 : (true === $c ? 2 : d($e));",
        "$a = (!b($c)) instanceof D;",
        "$a = (yield b()) ?? $a;",
        "$a = (yield from b()) ?? $a;",
        "$a = (YIELD  from b()) ?? $a;",
        "\"{$a[($b)]}\";",
    ] {
        assert_keeps(f, &format!("<?php {src}"));
    }
}

#[test]
fn jump_statements_spacing() {
    let f = &JumpStatementsSpacing;
    assert_fixes(
        f,
        "<?php\n{\n    a();\n    // b\n    return 1; // c\n    d();\n}",
        "<?php\n{\n    a();\n\n    // b\n    return 1; // c\n\n    d();\n}",
    );
    assert_fixes(
        f,
        "<?php\n{\n\n    return function () { return 1; };\n\n}",
        "<?php\n{\n    return function () {\nreturn 1;\n };\n}",
    );
    assert_fixes(
        f,
        "<?php\nswitch ($a) {\n    case 1:\n        b();\n        break;\n\n    default:\n}",
        "<?php\nswitch ($a) {\n    case 1:\n        b();\n\n        break;\n    default:\n}",
    );
    for src in [
        "<?php\n{\n    yield 1;\n    yield 2;\n}",
        "<?php\na();\n$b = yield 1;\nc();",
        "<?php\na();\n$b = $c ?? throw new D();\ne();",
    ] {
        assert_keeps(f, src);
    }
}

#[test]
fn block_control_structure_spacing() {
    let f = &BlockControlStructureSpacing;
    assert_fixes(
        f,
        "<?php\na();\nif ($b) {\n} else {\n}\ndo {\n} while ($c);\nd();",
        "<?php\na();\n\nif ($b) {\n} else {\n}\n\ndo {\n} while ($c);\n\nd();",
    );
    assert_fixes(
        f,
        "<?php\nswitch ($a) {\n    case 1:\n    case 2:\n        break;\n    default:\n}\nb();",
        "<?php\n\nswitch ($a) {\n    case 1:\n    case 2:\n        break;\n\n    default:\n}\n\nb();",
    );
    assert_fixes(
        f,
        "<?php\nfoo:\nwhile ($a):\nendwhile;\nb();",
        "<?php\nfoo:\n\nwhile ($a):\nendwhile;\n\nb();",
    );
    // the if wants no blank line before the next case, but the case does
    let switch =
        "<?php\n\nswitch ($a) {\n    case 1:\n        b();\n\n        if ($c) {\n        }\n";
    assert_keeps(f, &format!("{switch}    case 2:\n}}"));
    assert_keeps(f, &format!("{switch}\n    case 2:\n}}"));
    assert_keeps(f, "<?php\nenum A {\n    const B = 1;\n    case C;\n}");
    assert_keeps(
        f,
        "<?php\n$a = match ($b) {\n    1 => 2,\n    default => 3,\n};",
    );
}

#[test]
fn require_constructor_property_promotion() {
    let f = &RequireConstructorPropertyPromotion;
    let class = |property: &str, parameter: &str, body: &str| {
        format!(
            "<?php\nclass A\n{{\n{property}\n    public function __construct({parameter})\n    {{\n{body}    }}\n}}"
        )
    };
    assert_fixes(
        f,
        &class(
            "    /** @var ?B */\n    private ?B $b;\n\n    protected $c = 1;\n",
            "?B $b, $c",
            "        $this->b = $b;\n        $this->c = $c;\n",
        ),
        "<?php\nclass A\n{\n    public function __construct(private ?B $b, protected $c = 1)\n    {\n    }\n}",
    );
    for (property, parameter, body) in [
        ("private int $b;", "string $b", "$this->b = $b;"),
        (
            "/** @var int in cm */\n    private int $b;",
            "int $b",
            "$this->b = $b;",
        ),
        ("#[C]\n    private int $b;", "int $b", "$this->b = $b;"),
        ("private int $b;", "int $b", "$b++;\n$this->b = $b;"),
        ("private int $b;", "int $b", "if ($b) {\n$this->b = $b;\n}"),
        ("private int $b; // in cm", "int $b", "$this->b = $b;"),
        // PHP rejects these as parameters
        ("private static $b;", "$b", "$this->b = $b;"),
        ("var $b;", "$b", "$this->b = $b;"),
        ("private B $b;", "B $b = null", "$this->b = $b;"),
        // other code would go too
        ("private $b, $c;", "$b", "$this->b = $b;"),
        ("private $b; private $c;", "$b", "$this->b = $b;"),
        ("private $b;", "$b", "$this->b = $b; c();"),
        // it does not always run
        (
            "private $b;",
            "$b",
            "foreach ($c as $d) {\n$this->b = $b;\n}",
        ),
        ("private $b;", "&$b", "$this->b = $b;"),
    ] {
        assert_keeps(
            f,
            &class(
                &format!("    {property}\n"),
                parameter,
                &format!("        {body}\n"),
            ),
        );
    }
}
