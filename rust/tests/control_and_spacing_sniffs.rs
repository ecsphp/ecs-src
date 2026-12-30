//! Cases of sniffs for control structures, arguments, arrays and trait imports,
//! also where they differ from blink, which breaks the code there.

use ecs_rust::fixer::Fixer;
use ecs_rust::rules::{
    DisallowTrailingMultiLineTernaryOperator, FunctionCallArgumentSpacing,
    HereNowdocIdentifierSpacing, Psr2SwitchDeclaration, RequireCombinedAssignmentOperator,
    SingleLineArrayWhitespace, SlevomatNewWithParentheses, SquizControlSignature,
    TraitUseDeclaration, ZendClosingTag,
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
fn zend_closing_tag() {
    let f = &ZendClosingTag;
    assert_fixes(f, "<p>\n<?php a() ?>\n", "<p>\n<?php a(); \n");
    assert_fixes(f, "<?php if ($a) {} ?>", "<?php if ($a) {} \n");
    // blink leaves out the ";"
    assert_fixes(
        f,
        "<?php $a = function () {} ?>",
        "<?php $a = function () {}; \n",
    );
    assert_keeps(f, "<?= $a ?>\n");
    assert_keeps(f, "<?php a(); ?>\n<p>");
}

#[test]
fn here_nowdoc_identifier_spacing() {
    let f = &HereNowdocIdentifierSpacing;
    assert_fixes(
        f,
        "<?php a(<<< \t'A'\n<<< b\nA, b<<< A\n$c\nA);",
        "<?php a(<<<'A'\n<<< b\nA, b<<<A\n$c\nA);",
    );
    assert_keeps(f, "<?php '<<< A'; 1 << 2;");
}

#[test]
fn function_call_argument_spacing() {
    let f = &FunctionCallArgumentSpacing;
    assert_fixes(
        f,
        "<?php a($b ,$c,  $d); $e->{'f'}(1 , 2); $g(1,2)(3,4);",
        "<?php a($b, $c, $d); $e->{'f'}(1, 2); $g(1, 2)(3, 4);",
    );
    assert_fixes(f, "<?php a($b\n    , $c);", "<?php a($b,\n     $c);");
    assert_fixes(
        f,
        "<?php a($b // c\n    , $c);",
        "<?php a($b, // c\n     $c);",
    );
    assert_keeps(
        f,
        "<?php function a($b ,$c) {} a([1,2], #[A, B] fn () => 1,);",
    );
    assert_keeps(f, "<?php a(<<<A\n  b\n  A\n  , 1);");
}

#[test]
fn single_line_array_whitespace() {
    let f = &SingleLineArrayWhitespace::default();
    assert_fixes(
        f,
        "<?php $a = [ 1 ,2,  array( 3,4 ) , b(5 ,6) ];",
        "<?php $a = [1, 2, array(3, 4), b(5 ,6)];",
    );
    assert_keeps(f, "<?php $a = [ ]; $a[ 1 ] = [\n 1 ,[ 2 ]];");
}

#[test]
fn disallow_trailing_multi_line_ternary_operator() {
    let f = &DisallowTrailingMultiLineTernaryOperator;
    assert_fixes(
        f,
        "<?php\n$a = $b ?\n    c() :\n    d();",
        "<?php\n$a = $b\n\t? c()\n\t: d();",
    );
    assert_fixes(
        f,
        "<?php\n$a = $b ? // c\n    c() :\n    d();",
        "<?php\n$a = $b\n\t? // c\n    c()\n\t: d();",
    );
    assert_keeps(f, "<?php\n$a = $b\n    ? c()\n    : d(); $e = $b ?:\n 1;");
    // blink drops the comment
    assert_keeps(f, "<?php\n$a = $b /* c */ ?\n    c() :\n    d();");
}

#[test]
fn new_with_parentheses() {
    let f = &SlevomatNewWithParentheses;
    assert_fixes(
        f,
        "<?php [new A, new $a->b['c'], new static, new (a()), new \\A\\B ?: 1];",
        "<?php [new A(), new $a->b['c'](), new static(), new (a())(), new \\A\\B() ?: 1];",
    );
    // blink puts the parentheses at the end of the expression
    assert_fixes(
        f,
        "<?php new A . 'b'; new A instanceof B; new A ?>",
        "<?php new A() . 'b'; new A() instanceof B; new A() ?>",
    );
    assert_keeps(
        f,
        "<?php new class {}; new A(); new #[B] class {}; new $a::$b();",
    );
}

#[test]
fn require_combined_assignment_operator() {
    let f = &RequireCombinedAssignmentOperator;
    assert_fixes(
        f,
        "<?php $a = $a + 1; $a->b = $a->b . 'c'; A::$b = A::$b ** 2; $a['b'] = $a['b'] * 2;",
        "<?php $a += 1; $a->b .= 'c'; A::$b **= 2; $a['b'] *= 2;",
    );
    assert_fixes(
        f,
        "<?php $a = $a . (1 ? 2 : 3); $a = $a & 1 === 2;",
        "<?php $a .= (1 ? 2 : 3); $a &= 1 === 2;",
    );
    assert_keeps(
        f,
        "<?php $a = $b + 1; $a = $a + 1 - 2; $a['b'] = $a['b'] + $c;",
    );
    // these change their result or lose a comment in blink
    assert_keeps(
        f,
        "<?php $a = $a % 2 === 0; $a = $a + 1 ? 2 : 3; $a = $a . 1 && $b; $a = $a * 2 . 'b';",
    );
    assert_keeps(f, "<?php $a[b()] = $a[b()] + 1; $a[$i++] = $a[$i++] + 1;");
    assert_keeps(f, "<?php $$a = $a + 1; $a = $a /* b */ + 1;");
}

#[test]
fn psr2_switch_declaration() {
    let f = &Psr2SwitchDeclaration::default();
    assert_fixes(
        f,
        "<?php\nswitch ($a) {\n    CASE  1 :\n\n        b();\n      break;\n    case 2;\n        c(); break;\n}",
        "<?php\nswitch ($a) {\n    case 1:\n        b();\n        break;\n    case 2:\n        c();\n        break;\n}",
    );
    assert_fixes(
        f,
        "<?php\nswitch ($a) {\n    case 1:\n    case 2: return 3;\n    default:\n}",
        "<?php\nswitch ($a) {\n    case 1:\n    case 2:\n        return 3;\n    default:\n}",
    );
    assert_fixes(
        f,
        "<?php\nswitch ($a) {\n    case 1:\n        if ($b) { break; }\n        c(function () { return 1; }); break;\n}",
        "<?php\nswitch ($a) {\n    case 1:\n        if ($b) { break; }\n        c(function () { return 1; });\n        break;\n}",
    );
    // "\" on a line of its own would be a syntax error
    assert_keeps(
        f,
        "<?php\nswitch ($a) {\n    case 1:\n        b();\n        \\exit();\n    case 2:\n        c();\n        break;\n}",
    );
    assert_keeps(
        f,
        "<?php\nswitch ($a) {\n    case 1: {\n        b(); break;\n    }\n}\nmatch ($a) { DEFAULT => 1 };",
    );
    // blink puts the colon into the comment
    assert_fixes(
        f,
        "<?php\nswitch ($a) {\n    case 1 // b\n?>\n<p>\n<?php\n        break;\n}",
        "<?php\nswitch ($a) {\n    case 1: // b\n?>\n<p>\n<?php\n        break;\n}",
    );
}

#[test]
fn squiz_control_signature() {
    let f = &SquizControlSignature::default();
    assert_fixes(
        f,
        "<?php\nif($a){\n    b();\n}\nelseif  ($a)\n{\n    c();\n}else{\n    d();\n}",
        "<?php\nif ($a) {\n    b();\n} elseif ($a) {\n    c();\n} else {\n    d();\n}",
    );
    assert_fixes(
        f,
        "<?php\ntry{ a();\n} catch(B $b) {\n}\ndo {\n} while($a) ;",
        "<?php\ntry {\na();\n} catch (B $b) {\n}\ndo {\n} while ($a);",
    );
    assert_fixes(
        f,
        "<?php\nif ($a) // b\n{\n    c();\n}",
        "<?php\nif ($a) { // b\nc();\n}",
    );
    assert_fixes(
        f,
        "<?php\nforeach ($a as $b): ?>\n<p>\n<?php endforeach;",
        "<?php\nforeach ($a as $b) : ?>\n<p>\n<?php endforeach;",
    );
    assert_keeps(f, "<?php\nif ($a) {\n}\n// b\nelse {\n}\n$a->if(1);");
}

#[test]
fn trait_use_declaration() {
    let f = &TraitUseDeclaration;
    assert_fixes(
        f,
        "<?php\nclass A\n{\n\n    use  B,C;\n    private $a;\n}",
        "<?php\nclass A\n{\n    use B;\n    use C;\n\n    private $a;\n}",
    );
    assert_fixes(
        f,
        "<?php\nclass A\n{\n    use B; use C;\n\n}",
        "<?php\nclass A\n{\n    use B;\n    use C;\n}",
    );
    assert_fixes(
        f,
        "<?php\nclass A\n{\n    use B ,C\n    {\n\n        B::a  insteadof C ; C::a\n            as b;\n\n    }\n}",
        "<?php\nclass A\n{\n    use B, C {\n        B::a insteadof C;\nC::a as b;\n    }\n}",
    );
    assert_keeps(f, "<?php\nuse A, B;\n$a = function () use  ($b) {};");
}
