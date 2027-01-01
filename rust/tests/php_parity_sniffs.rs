//! Cases where blink or ecs-rust gave other code than PHP ECS; the expected code
//! is what PHP ECS gives for the same rule and options.

use ecs_rust::ecs_config::read;
use ecs_rust::stream::Stream;

fn fix(class: &str, config: &str, code: &str) -> String {
    let class = class.replace('\\', "\\\\");
    let json = format!(r#"{{"rules": [{{"class": "{class}", "config": {config}}}]}}"#);
    let config = read(&json).unwrap();
    assert!(config.ignored_options.is_empty());
    let mut s = Stream::from_source(code.as_bytes());
    for fixer in &config.fixers {
        let _ = fixer.is_candidate(&s) && fixer.fix(&mut s);
    }
    String::from_utf8(s.render()).unwrap()
}

#[test]
fn useless_ternary_operator() {
    let code = concat!(
        "<?php\n",
        "$a = $x === 1 ? true : true;\n",
        "$b = $x === 1 ? false : false;\n",
        "$c = $a === 1 ?: false;\n",
        "$d = $a === 1 ?: true;\n",
        "$e = $a ?: false;\n",
        "$f = !$a ?: false;\n",
        "$g = $a > 1 ? true : true;\n",
        "$h = $a instanceof B ?: false;\n",
        "$i = isset($a) ?: false;\n",
        "$j = ($a === 1) ?: false;\n",
        "$k = $a === 1 ?  : false;\n",
        "$l = $a === 1 ? TRUE : FALSE;\n",
        "$n = $a === 1 ?: null;\n",
        "$o = $a && $b ?: false;\n",
        "$p = foo($a === 1 ?: false);\n",
    );
    let want = concat!(
        "<?php\n",
        "$a = $x === 1;\n",
        "$b = $x !== 1;\n",
        "$c = $a === 1;\n",
        "$d = $a === 1;\n",
        "$e = $a ?: false;\n",
        "$f = !$a ?: false;\n",
        "$g = $a > 1;\n",
        "$h = $a instanceof B ?: false;\n",
        "$i = isset($a) ?: false;\n",
        "$j = ($a === 1) ?: false;\n",
        "$k = $a === 1;\n",
        "$l = $a === 1;\n",
        "$n = $a === 1 ?: null;\n",
        "$o = $a && $b;\n",
        "$p = foo($a === 1);\n",
    );
    assert_eq!(
        fix(
            r"SlevomatCodingStandard\Sniffs\ControlStructures\UselessTernaryOperatorSniff",
            r#"{}"#,
            code
        ),
        want
    );
}

#[test]
fn for_loop_declaration_tabs() {
    let code = concat!(
        "<?php\n",
        "for (\t$i = 0;\t$i < 10;\t$i++\t) {\n",
        "}\n",
        "for ($i = 0;\t\t$i < 10; $i++) {\n",
        "}\n",
        "for ($i = 0\t; $i < 10\t; $i++) {\n",
        "}\n",
        "for (\t\t$i = 0; $i < 10; $i++\t\t) {\n",
        "}\n",
        "for ( $i = 0;$i < 10;$i++ ) {\n",
        "}\n",
        "for ($i = 0;  $i < 10;  $i++) {\n",
        "}\n",
        "for ($i = 0 ; $i < 10 ; $i++) {\n",
        "}\n",
        "for (;;) {\n",
        "}\n",
        "for (\t;\t;\t) {\n",
        "}\n",
        "for ( ; ; ) {\n",
        "}\n",
        "for ($i = 0;\n",
        "\t$i < 10;\n",
        "\t$i++) {\n",
        "}\n",
        "for (\n",
        "    $i = 0;\n",
        "    $i < 10;\n",
        "    $i++\n",
        ") {\n",
        "}\n",
        "for ($i = 0, $j = 1;\t$i < 10;) {\n",
        "}\n",
        "for ($i = 0; $i < 10;\t) {\n",
        "}\n",
        "for ($i = 0; $i < 10; \t$i++) {\n",
        "}\n",
    );
    let want = concat!(
        "<?php\n",
        "for ($i = 0; $i < 10; $i++) {\n",
        "}\n",
        "for ($i = 0; $i < 10; $i++) {\n",
        "}\n",
        "for ($i = 0; $i < 10; $i++) {\n",
        "}\n",
        "for ($i = 0; $i < 10; $i++) {\n",
        "}\n",
        "for ($i = 0; $i < 10; $i++) {\n",
        "}\n",
        "for ($i = 0; $i < 10; $i++) {\n",
        "}\n",
        "for ($i = 0; $i < 10; $i++) {\n",
        "}\n",
        "for (;;) {\n",
        "}\n",
        "for (;;) {\n",
        "}\n",
        "for (;;) {\n",
        "}\n",
        "for ($i = 0; $i < 10; $i++) {\n",
        "}\n",
        "for ($i = 0; $i < 10; $i++) {\n",
        "}\n",
        "for ($i = 0, $j = 1; $i < 10;) {\n",
        "}\n",
        "for ($i = 0; $i < 10;) {\n",
        "}\n",
        "for ($i = 0; $i < 10; $i++) {\n",
        "}\n",
    );
    assert_eq!(
        fix(
            r"PHP_CodeSniffer\Standards\Squiz\Sniffs\ControlStructures\ForLoopDeclarationSniff",
            r#"{}"#,
            code
        ),
        want
    );
}

#[test]
fn native_function_invocation_constructs() {
    let code = concat!(
        "<?php\n",
        "namespace A;\n",
        "exit(1);\n",
        "die('x');\n",
        "eval('1;');\n",
        "$a = strlen('a') + count($b) + is_int($c);\n",
        "empty($a); isset($a); unset($a); list($a) = $b; array(1); print('a'); include('a.php');\n",
        "\\exit(1);\n",
        "function_exists('a') && compact('a') && \\defined('A');\n",
        "foo();\n",
    );
    let want = concat!(
        "<?php\n",
        "namespace A;\n",
        "exit(1);\n",
        "die('x');\n",
        "eval('1;');\n",
        "$a = \\strlen('a') + \\count($b) + \\is_int($c);\n",
        "empty($a); isset($a); unset($a); list($a) = $b; array(1); print('a'); include('a.php');\n",
        "exit(1);\n",
        "\\function_exists('a') && compact('a') && \\defined('A');\n",
        "foo();\n",
    );
    assert_eq!(
        fix(
            r"PhpCsFixer\Fixer\FunctionNotation\NativeFunctionInvocationFixer",
            r#"{}"#,
            code
        ),
        want
    );
}

#[test]
fn native_function_invocation_constructs_all() {
    let code = concat!(
        "<?php\n",
        "namespace A;\n",
        "exit(1);\n",
        "die('x');\n",
        "eval('1;');\n",
        "$a = strlen('a') + count($b) + is_int($c);\n",
        "empty($a); isset($a); unset($a); list($a) = $b; array(1); print('a'); include('a.php');\n",
        "\\exit(1);\n",
        "function_exists('a') && compact('a') && \\defined('A');\n",
        "foo();\n",
    );
    let want = concat!(
        "<?php\n",
        "namespace A;\n",
        "exit(1);\n",
        "die('x');\n",
        "eval('1;');\n",
        "$a = \\strlen('a') + \\count($b) + \\is_int($c);\n",
        "empty($a); isset($a); unset($a); list($a) = $b; array(1); print('a'); include('a.php');\n",
        "\\exit(1);\n",
        "\\function_exists('a') && \\compact('a') && \\defined('A');\n",
        "\\foo();\n",
    );
    assert_eq!(
        fix(
            r"PhpCsFixer\Fixer\FunctionNotation\NativeFunctionInvocationFixer",
            r#"{"include": ["@all"]}"#,
            code
        ),
        want
    );
}

#[test]
fn control_signature() {
    let code = concat!(
        "<?php\n",
        "if($a){\n",
        "}elseif($b)   {\n",
        "}else{\n",
        "}\n",
        "while($a)   {\n",
        "}\n",
        "do{\n",
        "}while($a);\n",
        "do {\n",
        "}   while ($a)  ;\n",
        "try{\n",
        "}catch(E $e){\n",
        "}finally{\n",
        "}\n",
        "foreach($a as $b)\n",
        "{\n",
        "}\n",
        "for(;;){ foo(); }\n",
        "switch($a){\n",
        "}\n",
        "$x = match($a){\n",
        "    1 => 2,\n",
        "};\n",
        "if ($a) { foo(); }\n",
        "if ($a) {\n",
        "\n",
        "    foo();\n",
        "}\n",
        "if ($a) { // c\n",
        "}\n",
        "if ($a) /* c */ {\n",
        "}\n",
        "else\n",
        "{\n",
        "}\n",
        "if ($a)\n",
        "    foo();\n",
        "else\n",
        "    bar();\n",
        "while ($a);\n",
        "if ($a) :\n",
        "elseif ($b):\n",
        "else :\n",
        "endif;\n",
        "try {\n",
        "}\n",
        "\n",
        "catch (E $e) {\n",
        "}\n",
        "do foo(); while ($a);\n",
        "if ($a) {\n",
        "} // c\n",
        "else {\n",
        "}\n",
    );
    let want = concat!(
        "<?php\n",
        "if ($a) {\n",
        "} elseif ($b) {\n",
        "} else {\n",
        "}\n",
        "while ($a) {\n",
        "}\n",
        "do {\n",
        "} while ($a);\n",
        "do {\n",
        "} while ($a);\n",
        "try {\n",
        "} catch (E $e) {\n",
        "} finally {\n",
        "}\n",
        "foreach ($a as $b) {\n",
        "}\n",
        "for (;;) {\n",
        "foo(); }\n",
        "switch ($a) {\n",
        "}\n",
        "$x = match ($a) {\n",
        "    1 => 2,\n",
        "};\n",
        "if ($a) {\n",
        "foo(); }\n",
        "if ($a) {\n",
        "\n",
        "    foo();\n",
        "}\n",
        "if ($a) { // c\n",
        "}\n",
        "if ($a) { /* c */ \n",
        "} else {\n",
        "}\n",
        "if ($a)\n",
        "    foo();\n",
        "else bar();\n",
        "while ($a);\n",
        "if ($a) :\n",
        "elseif ($b) :\n",
        "else :\n",
        "endif;\n",
        "try {\n",
        "} catch (E $e) {\n",
        "}\n",
        "do foo(); while ($a);\n",
        "if ($a) {\n",
        "} // c\n",
        "else {\n",
        "}\n",
    );
    assert_eq!(
        fix(
            r"PHP_CodeSniffer\Standards\Squiz\Sniffs\ControlStructures\ControlSignatureSniff",
            r#"{}"#,
            code
        ),
        want
    );
}

#[test]
fn control_signature_tags() {
    let code = concat!(
        "<?php\n",
        "if ($a) { ?>\n",
        "<b>x</b>\n",
        "<?php } else { ?>\n",
        "<?php }\n",
        "if ($a): ?>\n",
        "<?php endif;\n",
        "if ($a){ ?>x<?php }\n",
    );
    let want = concat!(
        "<?php\n",
        "if ($a) { ?>\n",
        "<b>x</b>\n",
        "<?php } else { ?>\n",
        "<?php }\n",
        "if ($a) : ?>\n",
        "<?php endif;\n",
        "if ($a) {\n",
        "?>x<?php }\n",
    );
    assert_eq!(
        fix(
            r"PHP_CodeSniffer\Standards\Squiz\Sniffs\ControlStructures\ControlSignatureSniff",
            r#"{}"#,
            code
        ),
        want
    );
}

#[test]
fn control_signature_line_breaks() {
    let code = concat!(
        "<?php\n",
        "do {\n",
        "} while\n",
        "($a);\n",
        "if\n",
        "($a) {\n",
        "}\n",
        "try\n",
        "{\n",
        "}\n",
        "catch\n",
        "(E $e)\n",
        "{\n",
        "}\n",
        "if ($b) {\n",
        "}\n",
        "\n",
        "\n",
        "else {\n",
        "}\n",
    );
    let want = concat!(
        "<?php\n",
        "do {\n",
        "} while ($a);\n",
        "if ($a) {\n",
        "}\n",
        "try {\n",
        "} catch (E $e) {\n",
        "}\n",
        "if ($b) {\n",
        "} \n",
        "else {\n",
        "}\n",
    );
    assert_eq!(
        fix(
            r"PHP_CodeSniffer\Standards\Squiz\Sniffs\ControlStructures\ControlSignatureSniff",
            r#"{}"#,
            code
        ),
        want
    );
}

#[test]
fn control_signature_blank_lines() {
    let code = concat!(
        "<?php\n",
        "if ($a1) {\n",
        "}\n",
        "else {\n",
        "}\n",
        "if ($a2) {\n",
        "}\n",
        "\n",
        "else {\n",
        "}\n",
        "if ($a3) {\n",
        "}\n",
        "\n",
        "\n",
        "else {\n",
        "}\n",
        "if ($a4) {\n",
        "}\n",
        "\n",
        "\n",
        "\n",
        "else {\n",
        "}\n",
        "if ($a5) {\n",
        "}\n",
        "\n",
        "\n",
        "\n",
        "\n",
        "else {\n",
        "}\n",
        "if ($b) {\n",
        "}  \n",
        "  \n",
        "  \n",
        "  else {\n",
        "}\n",
        "do {\n",
        "}\n",
        "\n",
        "\n",
        "\n",
        "while ($a);\n",
        "try {\n",
        "}\n",
        "\n",
        "\n",
        "\n",
        "catch (E $e) {\n",
        "}\n",
        "\n",
        "\n",
        "\n",
        "finally {\n",
        "}\n",
    );
    let want = concat!(
        "<?php\n",
        "if ($a1) {\n",
        "} else {\n",
        "}\n",
        "if ($a2) {\n",
        "} else {\n",
        "}\n",
        "if ($a3) {\n",
        "} else {\n",
        "}\n",
        "if ($a4) {\n",
        "} else {\n",
        "}\n",
        "if ($a5) {\n",
        "} else {\n",
        "}\n",
        "if ($b) {\n",
        "} else {\n",
        "}\n",
        "do {\n",
        "} while ($a);\n",
        "try {\n",
        "} catch (E $e) {\n",
        "} finally {\n",
        "}\n",
    );
    assert_eq!(
        fix(
            r"PHP_CodeSniffer\Standards\Squiz\Sniffs\ControlStructures\ControlSignatureSniff",
            r#"{}"#,
            code
        ),
        want
    );
}

#[test]
fn control_signature_blank_lines_alone() {
    let code = concat!(
        "<?php\n",
        "if ($b) {\n",
        "}\n",
        "\n",
        "\n",
        "else {\n",
        "}\n",
    );
    let want = concat!("<?php\n", "if ($b) {\n", "} \n", "else {\n", "}\n",);
    assert_eq!(
        fix(
            r"PHP_CodeSniffer\Standards\Squiz\Sniffs\ControlStructures\ControlSignatureSniff",
            r#"{}"#,
            code
        ),
        want
    );
}

#[test]
fn concatenation_spacing() {
    let code = concat!(
        "<?php\n",
        "$a = $b . $c;\n",
        "$a = $b.$c;\n",
        "$a = $b\n",
        "    . $c  .  1;\n",
        "$a = $b .\n",
        "    $c;\n",
        "$a = $b\n",
        "\n",
        "    .\n",
        "\n",
        "    $c;\n",
        "$a = $b // c\n",
        "    . $c;\n",
        "$a = 1 . 2 . 1.5 . $x;\n",
        "$a = <<<EOT\n",
        "x\n",
        "EOT\n",
        "    . $b;\n",
        "$a = $b\n",
        ". $c;\n",
        "$a = $b\t.\t$c;\n",
    );
    let want = concat!(
        "<?php\n",
        "$a = $b.$c;\n",
        "$a = $b.$c;\n",
        "$a = $b.$c.(1);\n",
        "$a = $b.$c;\n",
        "$a = $b.$c;\n",
        "$a = $b // c\n",
        ".$c;\n",
        "$a = (1).(2).(1.5).$x;\n",
        "$a = <<<EOT\n",
        "x\n",
        "EOT\n",
        "    .$b;\n",
        "$a = $b.$c;\n",
        "$a = $b.$c;\n",
    );
    assert_eq!(
        fix(
            r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Strings\ConcatenationSpacingSniff",
            r#"{}"#,
            code
        ),
        want
    );
}

#[test]
fn concatenation_spacing_one() {
    let code = concat!(
        "<?php\n",
        "$a = $b . $c;\n",
        "$a = $b.$c;\n",
        "$a = $b\n",
        "    . $c  .  1;\n",
        "$a = $b .\n",
        "    $c;\n",
        "$a = $b\n",
        "\n",
        "    .\n",
        "\n",
        "    $c;\n",
        "$a = $b // c\n",
        "    . $c;\n",
        "$a = 1 . 2 . 1.5 . $x;\n",
        "$a = <<<EOT\n",
        "x\n",
        "EOT\n",
        "    . $b;\n",
        "$a = $b\n",
        ". $c;\n",
        "$a = $b\t.\t$c;\n",
    );
    let want = concat!(
        "<?php\n",
        "$a = $b . $c;\n",
        "$a = $b . $c;\n",
        "$a = $b\n",
        " . $c . 1;\n",
        "$a = $b .     $c;\n",
        "$a = $b\n",
        "\n",
        " . \n",
        "    $c;\n",
        "$a = $b // c\n",
        " . $c;\n",
        "$a = 1 . 2 . 1.5 . $x;\n",
        "$a = <<<EOT\n",
        "x\n",
        "EOT\n",
        "    . $b;\n",
        "$a = $b . $c;\n",
        "$a = $b . $c;\n",
    );
    assert_eq!(
        fix(
            r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Strings\ConcatenationSpacingSniff",
            r#"{"spacing": 1}"#,
            code
        ),
        want
    );
}

#[test]
fn concatenation_spacing_two_ignore_newlines() {
    let code = concat!(
        "<?php\n",
        "$a = $b . $c;\n",
        "$a = $b.$c;\n",
        "$a = $b\n",
        "    . $c  .  1;\n",
        "$a = $b .\n",
        "    $c;\n",
        "$a = $b\n",
        "\n",
        "    .\n",
        "\n",
        "    $c;\n",
        "$a = $b // c\n",
        "    . $c;\n",
        "$a = 1 . 2 . 1.5 . $x;\n",
        "$a = <<<EOT\n",
        "x\n",
        "EOT\n",
        "    . $b;\n",
        "$a = $b\n",
        ". $c;\n",
        "$a = $b\t.\t$c;\n",
    );
    let want = concat!(
        "<?php\n",
        "$a = $b  .  $c;\n",
        "$a = $b  .  $c;\n",
        "$a = $b\n",
        "    .  $c  .  1;\n",
        "$a = $b  .\n",
        "    $c;\n",
        "$a = $b\n",
        "\n",
        "    .\n",
        "\n",
        "    $c;\n",
        "$a = $b // c\n",
        "    .  $c;\n",
        "$a = 1  .  2  .  1.5  .  $x;\n",
        "$a = <<<EOT\n",
        "x\n",
        "EOT\n",
        "    .  $b;\n",
        "$a = $b\n",
        ".  $c;\n",
        "$a = $b  .  $c;\n",
    );
    assert_eq!(
        fix(
            r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Strings\ConcatenationSpacingSniff",
            r#"{"spacing": 2, "ignoreNewlines": true}"#,
            code
        ),
        want
    );
}

#[test]
fn concatenation_spacing_ignore_newlines() {
    let code = concat!(
        "<?php\n",
        "$a = $b . $c;\n",
        "$a = $b.$c;\n",
        "$a = $b\n",
        "    . $c  .  1;\n",
        "$a = $b .\n",
        "    $c;\n",
        "$a = $b\n",
        "\n",
        "    .\n",
        "\n",
        "    $c;\n",
        "$a = $b // c\n",
        "    . $c;\n",
        "$a = 1 . 2 . 1.5 . $x;\n",
        "$a = <<<EOT\n",
        "x\n",
        "EOT\n",
        "    . $b;\n",
        "$a = $b\n",
        ". $c;\n",
        "$a = $b\t.\t$c;\n",
    );
    let want = concat!(
        "<?php\n",
        "$a = $b.$c;\n",
        "$a = $b.$c;\n",
        "$a = $b\n",
        "    .$c.(1);\n",
        "$a = $b.\n",
        "    $c;\n",
        "$a = $b\n",
        "\n",
        "    .\n",
        "\n",
        "    $c;\n",
        "$a = $b // c\n",
        "    .$c;\n",
        "$a = (1).(2).(1.5).$x;\n",
        "$a = <<<EOT\n",
        "x\n",
        "EOT\n",
        "    .$b;\n",
        "$a = $b\n",
        ".$c;\n",
        "$a = $b.$c;\n",
    );
    assert_eq!(
        fix(
            r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Strings\ConcatenationSpacingSniff",
            r#"{"spacing": 0, "ignoreNewlines": true}"#,
            code
        ),
        want
    );
}

#[test]
fn concatenation_spacing_one_line_break_after() {
    let code = concat!("<?php\n", "$a = $b .\n", "    $c;\n",);
    let want = concat!("<?php\n", "$a = $b .     $c;\n",);
    assert_eq!(
        fix(
            r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Strings\ConcatenationSpacingSniff",
            r#"{"spacing": 1}"#,
            code
        ),
        want
    );
}

#[test]
fn concatenation_spacing_one_line_break_before() {
    let code = concat!("<?php\n", "$a = $b\n", "    . $c;\n",);
    let want = concat!("<?php\n", "$a = $b\n", " . $c;\n",);
    assert_eq!(
        fix(
            r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Strings\ConcatenationSpacingSniff",
            r#"{"spacing": 1}"#,
            code
        ),
        want
    );
}

#[test]
fn concatenation_spacing_one_line_breaks_around() {
    let code = concat!("<?php\n", "$a = $b\n", "\n", "    .\n", "\n", "    $c;\n",);
    let want = concat!("<?php\n", "$a = $b\n", "\n", " .     $c;\n",);
    assert_eq!(
        fix(
            r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Strings\ConcatenationSpacingSniff",
            r#"{"spacing": 1}"#,
            code
        ),
        want
    );
}

#[test]
fn concatenation_spacing_one_after_another_fix() {
    let code = concat!("<?php\n", "$a = $b.$c;\n", "$a = $b .\n", "    $c;\n",);
    let want = concat!("<?php\n", "$a = $b . $c;\n", "$a = $b . $c;\n",);
    assert_eq!(
        fix(
            r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Strings\ConcatenationSpacingSniff",
            r#"{"spacing": 1}"#,
            code
        ),
        want
    );
}

#[test]
fn declare_strict_types_float() {
    let code = concat!("<?php\n", "declare(strict_types=1.0);\n", "$a = 1;\n",);
    let want = concat!(
        "<?php declare(strict_types=1);\n",
        "declare(strict_types=1.0);\n",
        "$a = 1;\n",
    );
    assert_eq!(
        fix(
            r"PhpCsFixer\Fixer\Strict\DeclareStrictTypesFixer",
            r#"{}"#,
            code
        ),
        want
    );
}

#[test]
fn declare_strict_types_other_float() {
    let code = concat!("<?php\n", "declare(strict_types=1.5);\n", "$a = 1;\n",);
    let want = concat!(
        "<?php declare(strict_types=1);\n",
        "declare(strict_types=1.5);\n",
        "$a = 1;\n",
    );
    assert_eq!(
        fix(
            r"PhpCsFixer\Fixer\Strict\DeclareStrictTypesFixer",
            r#"{}"#,
            code
        ),
        want
    );
}

#[test]
fn attribute_and_target_spacing_doc_comment() {
    let code = concat!(
        "<?php\n",
        "class A\n",
        "{\n",
        "    #[Foo]\n",
        "\n",
        "    /** doc */\n",
        "    public function a() {}\n",
        "\n",
        "    #[Foo]\n",
        "\n",
        "\n",
        "    public function c() {}\n",
        "\n",
        "    #[Foo] /** doc */ public function d() {}\n",
        "\n",
        "    #[Foo]\n",
        "    /** doc */\n",
        "\n",
        "    public function e() {}}\n",
    );
    let want = concat!(
        "<?php\n",
        "class A\n",
        "{\n",
        "    #[Foo]\n",
        "    /** doc */\n",
        "    public function a() {}\n",
        "\n",
        "    #[Foo]\n",
        "    public function c() {}\n",
        "\n",
        "    #[Foo]\n",
        "\t/** doc */ public function d() {}\n",
        "\n",
        "    #[Foo]\n",
        "    /** doc */\n",
        "\n",
        "    public function e() {}}\n",
    );
    assert_eq!(
        fix(
            r"SlevomatCodingStandard\Sniffs\Attributes\AttributeAndTargetSpacingSniff",
            r#"{}"#,
            code
        ),
        want
    );
}

#[test]
fn parent_call_spacing_expressions() {
    let code = concat!(
        "<?php\n",
        "class A extends B\n",
        "{\n",
        "    public function a()\n",
        "    {\n",
        "        $a = 1;\n",
        "        yield from parent::a();\n",
        "        $b = 2;\n",
        "        yield parent::a();\n",
        "        $c = 3;\n",
        "        return parent::a();\n",
        "    }\n",
        "\n",
        "    public function b()\n",
        "    {\n",
        "        $a = 1;\n",
        "        parent::b();\n",
        "        $b = 2;\n",
        "        $c = parent::b();\n",
        "        $d = 3;\n",
        "        echo parent::b();\n",
        "        $e = 1;\n",
        "        throw parent::b();\n",
        "    }\n",
        "\n",
        "    public function c()\n",
        "    {\n",
        "        $a = 1;\n",
        "        foo(parent::c());\n",
        "        $b = 2;\n",
        "        $x = yield from parent::c();\n",
        "        $c = 2;\n",
        "        print parent::c();\n",
        "        $c = 2;\n",
        "        yield 1 => parent::c();\n",
        "        $c = 2;\n",
        "        await(parent::c());\n",
        "    }\n",
        "}\n",
    );
    let want = concat!(
        "<?php\n",
        "class A extends B\n",
        "{\n",
        "    public function a()\n",
        "    {\n",
        "        $a = 1;\n",
        "        yield from parent::a();\n",
        "        $b = 2;\n",
        "        yield parent::a();\n",
        "        $c = 3;\n",
        "        return parent::a();\n",
        "    }\n",
        "\n",
        "    public function b()\n",
        "    {\n",
        "        $a = 1;\n",
        "\n",
        "        parent::b();\n",
        "\n",
        "        $b = 2;\n",
        "        $c = parent::b();\n",
        "        $d = 3;\n",
        "        echo\n",
        "\n",
        "parent::b();\n",
        "\n",
        "        $e = 1;\n",
        "        throw\n",
        "\n",
        "parent::b();\n",
        "    }\n",
        "\n",
        "    public function c()\n",
        "    {\n",
        "        $a = 1;\n",
        "        foo(parent::c());\n",
        "        $b = 2;\n",
        "        $x = yield from parent::c();\n",
        "        $c = 2;\n",
        "        print\n",
        "\n",
        "parent::c();\n",
        "\n",
        "        $c = 2;\n",
        "        yield 1 => parent::c();\n",
        "        $c = 2;\n",
        "        await(parent::c());\n",
        "    }\n",
        "}\n",
    );
    assert_eq!(
        fix(
            r"SlevomatCodingStandard\Sniffs\Classes\ParentCallSpacingSniff",
            r#"{}"#,
            code
        ),
        want
    );
}

#[test]
fn constant_spacing_enum_case() {
    let code = concat!(
        "<?php\n",
        "enum A: string\n",
        "{\n",
        "    const X = 1;\n",
        "    case B = 'b';\n",
        "    const Y = 2;\n",
        "\n",
        "\n",
        "    case C = 'c';\n",
        "    const Z = 3;\n",
        "    const W = 4;\n",
        "\n",
        "\n",
        "    const V = 5;\n",
        "    public function a() {}\n",
        "}\n",
        "class B\n",
        "{\n",
        "    const X = 1;\n",
        "    use T;\n",
        "    const Y = 2;\n",
        "\n",
        "\n",
        "    public $a;\n",
        "    const Z = 3;\n",
        "\n",
        "\n",
        "\n",
        "    const W = 3;\n",
        "}\n",
    );
    let want = concat!(
        "<?php\n",
        "enum A: string\n",
        "{\n",
        "    const X = 1;\n",
        "    case B = 'b';\n",
        "    const Y = 2;\n",
        "\n",
        "    case C = 'c';\n",
        "    const Z = 3;\n",
        "    const W = 4;\n",
        "\n",
        "    const V = 5;\n",
        "    public function a() {}\n",
        "}\n",
        "class B\n",
        "{\n",
        "    const X = 1;\n",
        "    use T;\n",
        "    const Y = 2;\n",
        "\n",
        "\n",
        "    public $a;\n",
        "    const Z = 3;\n",
        "\n",
        "    const W = 3;\n",
        "}\n",
    );
    assert_eq!(
        fix(
            r"SlevomatCodingStandard\Sniffs\Classes\ConstantSpacingSniff",
            r#"{}"#,
            code
        ),
        want
    );
}

#[test]
fn trait_use_order_lists() {
    let code = concat!(
        "<?php\n",
        "class A\n",
        "{\n",
        "    use Z, B;\n",
        "    use C;\n",
        "    use A;\n",
        "}\n",
        "class B\n",
        "{\n",
        "    use B, A;\n",
        "    use C;\n",
        "}\n",
        "class C\n",
        "{\n",
        "    use C;\n",
        "    use B, A;\n",
        "}\n",
        "class D\n",
        "{\n",
        "    use B;\n",
        "    use A;\n",
        "}\n",
        "class E\n",
        "{\n",
        "    use A;\n",
        "    use C, B;\n",
        "}\n",
        "class F\n",
        "{\n",
        "    use B { a as b; }\n",
        "    use A;\n",
        "}\n",
        "class G\n",
        "{\n",
        "    use D, C;\n",
        "    use B, A;\n",
        "}\n",
    );
    let want = concat!(
        "<?php\n",
        "class A\n",
        "{\n",
        "    use A;\n",
        "    use B, Z;\n",
        "    use C;\n",
        "}\n",
        "class B\n",
        "{\n",
        "    use A, B;\n",
        "    use C;\n",
        "}\n",
        "class C\n",
        "{\n",
        "    use A, B;\n",
        "    use C;\n",
        "}\n",
        "class D\n",
        "{\n",
        "    use A;\n",
        "    use B;\n",
        "}\n",
        "class E\n",
        "{\n",
        "    use A;\n",
        "    use B, C;\n",
        "}\n",
        "class F\n",
        "{\n",
        "    use A;\n",
        "    use B { a as b; }\n",
        "}\n",
        "class G\n",
        "{\n",
        "    use A, B;\n",
        "    use C, D;\n",
        "}\n",
    );
    assert_eq!(
        fix(
            r"SlevomatCodingStandard\Sniffs\Classes\TraitUseOrderSniff",
            r#"{}"#,
            code
        ),
        want
    );
}

#[test]
fn multi_line_condition_blank_line() {
    let code = concat!(
        "<?php\n",
        "if ($a\n",
        "    && $b\n",
        "\n",
        ") {\n",
        "    foo();\n",
        "}\n",
        "if ($a\n",
        "        && $b\n",
        "\n",
        "        ) {\n",
        "    foo();\n",
        "}\n",
        "    if ($a\n",
        "&& $b\n",
        "  \n",
        ") {\n",
        "        foo();\n",
        "    }\n",
        "if (\n",
        "    $a\n",
        "\n",
        "    && $b\n",
        ") {\n",
        "}\n",
        "if ($a &&\n",
        "    $b\n",
        "\n",
        "\n",
        ") {\n",
        "}\n",
    );
    let want = concat!(
        "<?php\n",
        "if ($a\n",
        "    && $b\n",
        "    \n",
        ") {\n",
        "    foo();\n",
        "}\n",
        "if ($a\n",
        "    && $b\n",
        "    \n",
        ") {\n",
        "    foo();\n",
        "}\n",
        "    if ($a\n",
        "        && $b\n",
        "    ) {\n",
        "        foo();\n",
        "    }\n",
        "if ($a\n",
        "    \n",
        "    && $b\n",
        ") {\n",
        "}\n",
        "if ($a \n",
        "    && $b\n",
        "    \n",
        "    \n",
        ") {\n",
        "}\n",
    );
    assert_eq!(
        fix(
            r"PHP_CodeSniffer\Standards\PEAR\Sniffs\ControlStructures\MultiLineConditionSniff",
            r#"{}"#,
            code
        ),
        want
    );
}

#[test]
fn pear_scope_closing_brace() {
    let code = concat!(
        "<?php\n",
        "switch ($x) {\n",
        "    case 1:\n",
        "        foo();\n",
        "    break;\n",
        "    default:\n",
        "        baz();\n",
        "            break;\n",
        "}\n",
        "if ($a) {\n",
        "    foo();\n",
        "    }\n",
        "function a()\n",
        "{\n",
        "    foo(); }\n",
        "while ($a) {\n",
        "  foo();\n",
        "        }\n",
        "class A {\n",
        "    function b() {\n",
        "        return 1;\n",
        "}\n",
        "    }\n",
        "if ($a):\n",
        "    foo();\n",
        "    endif;\n",
        "switch ($a) {\n",
        "    case 1:\n",
        "        return 1;\n",
        "    case 2: {\n",
        "        foo();\n",
        "    }\n",
        "    break;\n",
        "    case 3:\n",
        "        foo();\n",
        "        continue 2;\n",
        "    case 4:\n",
        "        throw new A();\n",
        "    case 5:\n",
        "        exit;\n",
        "}\n",
        "$a = function () {\n",
        "    return 1;\n",
        "    };\n",
        "$b = fn () => 1;\n",
        "$m = match ($a) {\n",
        "    1 => 2,\n",
        "    };\n",
    );
    let want = concat!(
        "<?php\n",
        "switch ($x) {\n",
        "    case 1:\n",
        "        foo();\n",
        "        break;\n",
        "    default:\n",
        "        baz();\n",
        "        break;\n",
        "}\n",
        "if ($a) {\n",
        "    foo();\n",
        "}\n",
        "function a()\n",
        "{\n",
        "    foo(); \n",
        "}\n",
        "while ($a) {\n",
        "  foo();\n",
        "}\n",
        "class A {\n",
        "    function b() {\n",
        "        return 1;\n",
        "    }\n",
        "}\n",
        "if ($a):\n",
        "    foo();\n",
        "endif;\n",
        "switch ($a) {\n",
        "    case 1:\n",
        "        return 1;\n",
        "    case 2: {\n",
        "        foo();\n",
        "        }\n",
        "    break;\n",
        "    case 3:\n",
        "        foo();\n",
        "        continue 2;\n",
        "    case 4:\n",
        "        throw new A();\n",
        "    case 5:\n",
        "        exit;\n",
        "}\n",
        "$a = function () {\n",
        "    return 1;\n",
        "};\n",
        "$b = fn () => 1;\n",
        "$m = match ($a) {\n",
        "    1 => 2,\n",
        "};\n",
    );
    assert_eq!(
        fix(
            r"PHP_CodeSniffer\Standards\PEAR\Sniffs\WhiteSpace\ScopeClosingBraceSniff",
            r#"{}"#,
            code
        ),
        want
    );
}

/// Runs the rules in this order on one stream, each sees the tokens the last one left.
fn fix_in_order(classes: &[&str], code: &str) -> String {
    let rules: Vec<String> = classes
        .iter()
        .map(|class| {
            let class = class.replace('\\', "\\\\");
            format!(r#"{{"class": "{class}", "config": {{}}}}"#)
        })
        .collect();
    let config = read(&format!(r#"{{"rules": [{}]}}"#, rules.join(","))).unwrap();
    let mut s = Stream::from_source(code.as_bytes());
    for class in classes {
        let fixer = config.fixers.iter().find(|f| f.name() == *class).unwrap();
        fixer.fix(&mut s);
        s.clear_empty_tokens();
    }
    String::from_utf8(s.render()).unwrap()
}

const USELESS_COMMENT: &str =
    r"Symplify\CodingStandard\Fixer\Commenting\RemoveUselessDefaultCommentFixer";
const CLOSING_TAG: &str = r"PHP_CodeSniffer\Standards\Zend\Sniffs\Files\ClosingTagSniff";

#[test]
fn class_member_spacing_after_a_removed_comment() {
    let code = "<?php\nclass A\n{\n    public $a;\n  \t\n\t // TODO: Implement a() method.\n    public function b()\n    {\n    }\n}\n";
    let want = "<?php\nclass A\n{\n    public $a;\n\n    public function b()\n    {\n    }\n}\n";
    let sniff = r"SlevomatCodingStandard\Sniffs\Classes\ClassMemberSpacingSniff";
    assert_eq!(fix_in_order(&[USELESS_COMMENT, sniff], code), want);
}

#[test]
fn method_spacing_after_a_removed_comment() {
    let code = "<?php\nclass A\n{\n    function a()\n    {\n    }\n  \t\n\t // TODO: Implement a() method.\n    function b()\n    {\n    }\n}\n";
    let want =
        "<?php\nclass A\n{\n    function a()\n    {\n    }\n\n    function b()\n    {\n    }\n}\n";
    let sniff = r"SlevomatCodingStandard\Sniffs\Classes\MethodSpacingSniff";
    assert_eq!(fix_in_order(&[USELESS_COMMENT, sniff], code), want);
}

#[test]
fn empty_comment_after_a_removed_comment() {
    let code = "<?php\n$a = 1;\n  \t\n\t// TODO: Implement a() method.\n    //\n$b = 1;\n";
    let want = "<?php\n$a = 1;\n\t\n\t\n$b = 1;\n";
    let sniff = r"SlevomatCodingStandard\Sniffs\Commenting\EmptyCommentSniff";
    assert_eq!(fix_in_order(&[USELESS_COMMENT, sniff], code), want);
}

#[test]
fn one_line_break_at_the_end_after_a_removed_closing_tag() {
    let eof = r"PhpCsFixer\Fixer\Whitespace\SingleBlankLineAtEofFixer";
    for code in [
        "<?php\nfoo();\n?>\n\n\n",
        "<?php\nfoo();\n?>",
        "<?php\nfoo() ?>\n",
    ] {
        assert_eq!(fix_in_order(&[CLOSING_TAG, eof], code), "<?php\nfoo();\n");
    }
}

#[test]
fn require_nowdoc() {
    let code = concat!(
        "<?php\n",
        "$a = <<<\"EOT\"\n    four\n      six\n  two\n\tab\tc\n    ab\tc\\\\d \\$e \\q\n    EOT;\n",
        "$b = <<<EOT\n    a\\\n    b\nEOT;\n",
        "$c = <<< EOT\n    a\nEOT;\n",
        "$d = b<<<EOT\n    a\nEOT;\n",
        "$e = <<<EOT\n    a\\n\nEOT;\n",
        "$f = <<<EOT\n    $a\nEOT;\n",
        "$g = <<<'EOT'\n    a\nEOT;\n",
        "$h = <<<EOT\nEOT;\n",
    );
    let want = concat!(
        "<?php\n",
        "$a = <<<'EOT'\n\tfour\n\t  six\n  two\n\tab  c\n\tab  c\\d $e \\q\n    EOT;\n",
        "$b = <<<'EOT'\n\ta\\\n\tb\nEOT;\n",
        "$c = <<< EOT\n\ta\nEOT;\n",
        "$d = b<<<EOT\n\ta\nEOT;\n",
        "$e = <<<EOT\n    a\\n\nEOT;\n",
        "$f = <<<EOT\n    $a\nEOT;\n",
        "$g = <<<'EOT'\n    a\nEOT;\n",
        "$h = <<<'EOT'\nEOT;\n",
    );
    let class = r"SlevomatCodingStandard\Sniffs\PHP\RequireNowdocSniff";
    assert_eq!(fix(class, "{}", code), want);

    let code = "<?php\r\n$a = <<<EOT\r\n    a\n    x\ty\r\nEOT;\r\n";
    let want = "<?php\r\n$a = <<<'EOT'\r\n\ta\n\tx y\r\nEOT;\r\n";
    assert_eq!(fix(class, "{}", code), want);
}

#[test]
fn double_quotes_of_dynamic_names_stay() {
    let class = r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Strings\DoubleQuoteUsageSniff";
    let code = "<?php\necho \"a ${b}\", \"${b[1]}\", \"\\${b}\", \"c\";\n";
    let want = "<?php\necho \"a ${b}\", \"${b[1]}\", '${b}', 'c';\n";
    assert_eq!(fix(class, "{}", code), want);
    let code = "<?php\necho \"a {$d(\"b\")}\", \"c\";\n";
    let want = "<?php\necho \"a {$d(\"b\")}\", 'c';\n";
    assert_eq!(fix(class, "{}", code), want);
}

#[test]
fn array_shape_with_more_keys_stays() {
    let class =
        r"SlevomatCodingStandard\Sniffs\Namespaces\FullyQualifiedClassNameInAnnotationSniff";
    let code = "<?php\nnamespace N;\nuse A\\Field;\n/**\n * @extends Field<array{a?: array<mixed>|null, ...<string, mixed>}>\n */\nclass S {}\n";
    let want = "<?php\nnamespace N;\nuse A\\Field;\n/**\n * @extends \\A\\Field<array{a?: array<mixed>|null, ...<string, mixed>}>\n */\nclass S {}\n";
    assert_eq!(fix(class, "{}", code), want);
}

#[test]
fn one_line_doc_comment_with_windows_line_breaks() {
    let class = r"SlevomatCodingStandard\Sniffs\Commenting\RequireOneLineDocCommentSniff";
    let code = "<?php\r\n\r\n/**\r\n * @noinspection X\r\n */\r\nclass A {}\r\n";
    let want = "<?php\r\n\r\n/** @noinspection X */\r\nclass A {}\r\n";
    assert_eq!(fix(class, "{}", code), want);
}

#[test]
fn minus_after_exit_is_a_sign() {
    let class = r"PHP_CodeSniffer\Standards\Squiz\Sniffs\WhiteSpace\OperatorSpacingSniff";
    let code = "<?php\nexit -1;\ndie -1;\n$a->exit -1;\n";
    let want = "<?php\nexit -1;\ndie -1;\n$a->exit - 1;\n";
    assert_eq!(fix(class, "{}", code), want);
}

#[test]
fn space_indent_before_tag_with_tabs() {
    let class = r"PHP_CodeSniffer\Standards\Generic\Sniffs\WhiteSpace\DisallowSpaceIndentSniff";
    let code = "<div>\n\t\t  <?php echo 1; ?>\n        <?php echo 1; ?>\n</div>\n";
    let want = "<div>\n\t\t  <?php echo 1; ?>\n\t\t<?php echo 1; ?>\n</div>\n";
    assert_eq!(fix(class, "{}", code), want);
}

#[test]
fn tabs_in_html_reach_the_next_tab_stop() {
    let class = r"PHP_CodeSniffer\Standards\Generic\Sniffs\WhiteSpace\DisallowTabIndentSniff";
    let code = "<?php if (1) { ?>\n    <?php } ?> \t\n<p>\t</p>\n<?php } ?>\t\t</th>\n";
    let want = "<?php if (1) { ?>\n    <?php } ?>  \n<p> </p>\n<?php } ?>      </th>\n";
    assert_eq!(fix(class, "{}", code), want);
}

#[test]
fn spaces_of_cast_arrays_stay() {
    let class = r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Arrays\ArrayBracketSpacingSniff";
    let code = "<?php\n$a = (object) [ 1 ];\n$b = (array)  [];\n$c = $x [ 1 ];\n";
    let want = "<?php\n$a = (object) [ 1 ];\n$b = (array)  [];\n$c = $x[1];\n";
    assert_eq!(fix(class, "{}", code), want);
}

#[test]
fn spaces_in_type_groups_stay() {
    let class =
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\WhiteSpace\ArbitraryParenthesesSpacingSniff";
    let code = "<?php\nclass A\n{\n    public ( B&C )|null $a;\n\n    function f(( B&C )|null $x): ( B&C )|null\n    {\n        return ( 1 + 2 );\n    }\n}\n";
    let want = "<?php\nclass A\n{\n    public ( B&C )|null $a;\n\n    function f(( B&C )|null $x): ( B&C )|null\n    {\n        return (1 + 2);\n    }\n}\n";
    assert_eq!(fix(class, "{}", code), want);
}

#[test]
fn open_tag_before_close_tag() {
    let class = r"PHP_CodeSniffer\Standards\PSR12\Sniffs\Files\OpenTagSniff";
    let code = "<?php echo 1 ?>\n";
    let want = "<?php\necho 1 ?>\n";
    assert_eq!(fix(class, "{}", code), want);
}

#[test]
fn class_instantiation_in_string_stays() {
    let class = r"PHP_CodeSniffer\Standards\PSR12\Sniffs\Classes\ClassInstantiationSniff";
    let code = "<?php\n$a = \"{$b(new Foo ?? '')}\";\n$c = new Foo;\n";
    let want = "<?php\n$a = \"{$b(new Foo ?? '')}\";\n$c = new Foo();\n";
    assert_eq!(fix(class, "{}", code), want);
}

#[test]
fn group_import_from_same_namespace_stays() {
    let class = r"SlevomatCodingStandard\Sniffs\Namespaces\UseFromSameNamespaceSniff";
    let code = "<?php\nnamespace A\\B;\nuse A\\B\\C;\nuse function A\\B\\{f, g};\nuse A\\B\\{D, E};\nuse const A\\B\\X;\n";
    let want = "<?php\nnamespace A\\B;\nuse function A\\B\\{f, g};\nuse A\\B\\{D, E};\n";
    assert_eq!(fix(class, "{}", code), want);
}

#[test]
fn null_on_last_position_keeps_spaces() {
    let class = r"SlevomatCodingStandard\Sniffs\TypeHints\NullTypeHintOnLastPositionSniff";
    let code = "<?php\n/** @param null | A $a\n * @param null|B|C $b\n * @return null | A */\nfunction f() {}\n";
    let want = "<?php\n/** @param A | null $a\n * @param B|C|null $b\n * @return null | A */\nfunction f() {}\n";
    assert_eq!(fix(class, "{}", code), want);
}

#[test]
fn ternary_on_next_line_with_tabs() {
    let class = r"SlevomatCodingStandard\Sniffs\ControlStructures\DisallowTrailingMultiLineTernaryOperatorSniff";
    let code = "<?php\nfunction f() {\n\treturn $a ?\n\t\t1 :\n\t\t2;\n}\n";
    let want = "<?php\nfunction f() {\n\treturn $a\n\t\t? 1\n\t\t: 2;\n}\n";
    assert_eq!(fix(class, "{}", code), want);
}

#[test]
fn condition_length_with_tab_before_comment() {
    let class = r"SlevomatCodingStandard\Sniffs\ControlStructures\RequireMultiLineConditionSniff";
    let code = "<?php\n\t\tif (!is_string($proxy) || $proxy === '' || !is_int($type) || $type < 0 || $type === 3) {\t// 3 is legacy for NONE\n\t\t\treturn 1;\n\t\t}\n";
    let want = "<?php\n\t\tif (\n\t\t\t!is_string($proxy)\n\t\t\t|| $proxy === ''\n\t\t\t|| !is_int($type)\n\t\t\t|| $type < 0\n\t\t\t|| $type === 3\n\t\t) {\t// 3 is legacy for NONE\n\t\t\treturn 1;\n\t\t}\n";
    assert_eq!(fix(class, "{}", code), want);
}

/// A pass that ends in a conflict fixes nothing, the next one still can:
/// https://github.com/ecsphp/ecs/issues/365
#[test]
fn function_call_signature_after_conflict() {
    let code = concat!(
        "<?php\n",
        "\n",
        "foo([\n",
        "    (new Foo(\n",
        "        'a',\n",
        "        'b'))->bar(),\n",
        "]);\n",
    );
    let want = concat!(
        "<?php\n",
        "\n",
        "foo([\n",
        "    (new Foo(\n",
        "        'a',\n",
        "        'b'\n",
        "    ))->bar(),\n",
        "]);\n",
    );
    assert_eq!(
        fix(
            r"PHP_CodeSniffer\Standards\PSR2\Sniffs\Methods\FunctionCallSignatureSniff",
            "{}",
            code
        ),
        want
    );
}
