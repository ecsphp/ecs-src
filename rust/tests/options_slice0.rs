//! Options of PHP_CodeSniffer sniffs; the expected code and errors come from blink.

use std::path::Path;

use ecs_rust::ecs_config::read;
use ecs_rust::fixer::Fixer;
use ecs_rust::runner::find_errors;
use ecs_rust::stream::Stream;

fn fixers(class: &str, config: &str) -> Vec<Box<dyn Fixer>> {
    let class = class.replace('\\', "\\\\");
    let json = format!(r#"{{"rules": [{{"class": "{class}", "config": {config}}}]}}"#);
    let config = read(&json).unwrap();
    assert!(config.ignored_options.is_empty());
    config.fixers
}

fn fix(class: &str, config: &str, code: &str) -> String {
    let mut s = Stream::from_source(code.as_bytes());
    for fixer in &fixers(class, config) {
        let _ = fixer.is_candidate(&s) && fixer.fix(&mut s);
    }
    String::from_utf8(s.render()).unwrap()
}

/// The line, the message and the checker of each error.
fn errors(class: &str, config: &str, code: &str) -> Vec<(usize, String, String)> {
    let found = find_errors(&fixers(class, config), code.as_bytes(), Path::new("a.php"));
    let line = |e: ecs_rust::phpcs_report::CodingError| (e.line, e.message, e.checker);
    found.into_iter().map(line).collect()
}

fn error(line: usize, message: &str, checker: &str) -> (usize, String, String) {
    (line, message.to_string(), checker.to_string())
}

const ARRAY_INDENT: &str = r"PHP_CodeSniffer\Standards\Generic\Sniffs\Arrays\ArrayIndentSniff";

const ARRAY_INDENT_CODE: &str = "<?php\n$a = [\n  1,\n        2,\n];\n";

#[test]
fn array_indent_0() {
    assert_eq!(
        fix(ARRAY_INDENT, r#"{"indent": 2}"#, ARRAY_INDENT_CODE),
        "<?php\n$a = [\n  1,\n  2,\n];\n"
    );
}

#[test]
fn array_indent_1() {
    assert_eq!(
        fix(ARRAY_INDENT, r#"{"indent": 8}"#, ARRAY_INDENT_CODE),
        "<?php\n$a = [\n        1,\n        2,\n];\n"
    );
}

const LINE_ENDINGS: &str = r"PHP_CodeSniffer\Standards\Generic\Sniffs\Files\LineEndingsSniff";

const LINE_ENDINGS_CODE: &str = "<?php\n$a = 1;\n$b = 2;\n";

#[test]
fn line_endings_0() {
    assert_eq!(
        fix(LINE_ENDINGS, r#"{"eolChar": "\\r\\n"}"#, LINE_ENDINGS_CODE),
        "<?php\r\n$a = 1;\r\n$b = 2;\r\n"
    );
}

#[test]
fn line_endings_1() {
    assert_eq!(
        fix(LINE_ENDINGS, r#"{"eolChar": "\\r"}"#, LINE_ENDINGS_CODE),
        "<?php\r$a = 1;\r$b = 2;\r"
    );
}

const LINE_ENDINGS_TO_LF: &str = r"PHP_CodeSniffer\Standards\Generic\Sniffs\Files\LineEndingsSniff";

const LINE_ENDINGS_TO_LF_CODE: &str = "<?php\r\n$a = 1;\r\n";

#[test]
fn line_endings_to_lf_0() {
    assert_eq!(
        fix(
            LINE_ENDINGS_TO_LF,
            r#"{"eolChar": "\\r\\n"}"#,
            LINE_ENDINGS_TO_LF_CODE
        ),
        "<?php\r\n$a = 1;\r\n"
    );
}

#[test]
fn line_endings_to_lf_1() {
    assert_eq!(
        fix(
            LINE_ENDINGS_TO_LF,
            r#"{"eolChar": "\\n"}"#,
            LINE_ENDINGS_TO_LF_CODE
        ),
        "<?php\n$a = 1;\n"
    );
}

const LINE_LENGTH: &str = r"PHP_CodeSniffer\Standards\Generic\Sniffs\Files\LineLengthSniff";

const LINE_LENGTH_CODE: &str = "<?php\n$a = 'xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx';\n$b = 1; // y y y y y y y y y y y y y y y y y y y y y y y y y y y y y y y y y y y y y y y y \n// zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz\n";

#[test]
fn line_length_0() {
    assert_eq!(
        errors(
            LINE_LENGTH,
            r#"{"absoluteLineLimit": 50}"#,
            LINE_LENGTH_CODE
        ),
        [
            error(
                2,
                "Line exceeds maximum limit of 50 characters; contains 58 characters",
                r"PHP_CodeSniffer\Standards\Generic\Sniffs\Files\LineLengthSniff.MaxExceeded"
            ),
            error(
                3,
                "Line exceeds maximum limit of 50 characters; contains 91 characters",
                r"PHP_CodeSniffer\Standards\Generic\Sniffs\Files\LineLengthSniff.MaxExceeded"
            ),
            error(
                4,
                "Line exceeds maximum limit of 50 characters; contains 73 characters",
                r"PHP_CodeSniffer\Standards\Generic\Sniffs\Files\LineLengthSniff.MaxExceeded"
            ),
        ]
    );
}

#[test]
fn line_length_1() {
    assert_eq!(
        errors(
            LINE_LENGTH,
            r#"{"absoluteLineLimit": 50, "ignoreComments": true}"#,
            LINE_LENGTH_CODE
        ),
        [error(
            2,
            "Line exceeds maximum limit of 50 characters; contains 58 characters",
            r"PHP_CodeSniffer\Standards\Generic\Sniffs\Files\LineLengthSniff.MaxExceeded"
        ),]
    );
}

#[test]
fn line_length_2() {
    assert_eq!(
        errors(LINE_LENGTH, r#"{"absoluteLineLimit": 0}"#, LINE_LENGTH_CODE),
        []
    );
}

#[test]
fn line_length_3() {
    assert_eq!(
        errors(
            LINE_LENGTH,
            r#"{"lineLimit": 90, "absoluteLineLimit": 60}"#,
            LINE_LENGTH_CODE
        ),
        [
            error(
                3,
                "Line exceeds maximum limit of 60 characters; contains 91 characters",
                r"PHP_CodeSniffer\Standards\Generic\Sniffs\Files\LineLengthSniff.MaxExceeded"
            ),
            error(
                4,
                "Line exceeds maximum limit of 60 characters; contains 73 characters",
                r"PHP_CodeSniffer\Standards\Generic\Sniffs\Files\LineLengthSniff.MaxExceeded"
            ),
        ]
    );
}

const SPACE_AFTER_CAST: &str =
    r"PHP_CodeSniffer\Standards\Generic\Sniffs\Formatting\SpaceAfterCastSniff";

const SPACE_AFTER_CAST_CODE: &str = "<?php\n$a = (int)$b + (int)  $c + (int)\n    $d;\n";

#[test]
fn space_after_cast_0() {
    assert_eq!(
        fix(SPACE_AFTER_CAST, r#"{"spacing": 0}"#, SPACE_AFTER_CAST_CODE),
        "<?php\n$a = (int)$b + (int)$c + (int)$d;\n"
    );
}

#[test]
fn space_after_cast_1() {
    assert_eq!(
        fix(SPACE_AFTER_CAST, r#"{"spacing": 2}"#, SPACE_AFTER_CAST_CODE),
        "<?php\n$a = (int)  $b + (int)  $c + (int)  $d;\n"
    );
}

#[test]
fn space_after_cast_2() {
    assert_eq!(
        fix(
            SPACE_AFTER_CAST,
            r#"{"spacing": 1, "ignoreNewlines": true}"#,
            SPACE_AFTER_CAST_CODE
        ),
        "<?php\n$a = (int) $b + (int) $c + (int)\n    $d;\n"
    );
}

const SPACE_AFTER_NOT: &str =
    r"PHP_CodeSniffer\Standards\Generic\Sniffs\Formatting\SpaceAfterNotSniff";

const SPACE_AFTER_NOT_CODE: &str = "<?php\n$a = !$b && !  $c && !\n    $d;\n";

#[test]
fn space_after_not_0() {
    assert_eq!(
        fix(SPACE_AFTER_NOT, r#"{"spacing": 0}"#, SPACE_AFTER_NOT_CODE),
        "<?php\n$a = !$b && !$c && !$d;\n"
    );
}

#[test]
fn space_after_not_1() {
    assert_eq!(
        fix(
            SPACE_AFTER_NOT,
            r#"{"spacing": 2, "ignoreNewlines": true}"#,
            SPACE_AFTER_NOT_CODE
        ),
        "<?php\n$a = !  $b && !  $c && !\n    $d;\n"
    );
}

const FORBIDDEN_FUNCTIONS: &str =
    r"PHP_CodeSniffer\Standards\Generic\Sniffs\PHP\ForbiddenFunctionsSniff";

const FORBIDDEN_FUNCTIONS_CODE: &str = "<?php\n$a = sizeof($b);\nmy_func(1);\n$o->my_func(1);\nprint 'x';\nvar_dump($a);\ncreate_function('', '');\n";

#[test]
fn forbidden_functions_0() {
    assert_eq!(
        errors(
            FORBIDDEN_FUNCTIONS,
            r#"{"forbiddenFunctions": {"MY_FUNC": "other", "print": null}}"#,
            FORBIDDEN_FUNCTIONS_CODE
        ),
        [
            error(
                3,
                "The use of function my_func() is forbidden; use other() instead",
                r"PHP_CodeSniffer\Standards\Generic\Sniffs\PHP\ForbiddenFunctionsSniff.FoundWithAlternative"
            ),
            error(
                5,
                "The use of function print() is forbidden",
                r"PHP_CodeSniffer\Standards\Generic\Sniffs\PHP\ForbiddenFunctionsSniff.Found"
            ),
        ]
    );
}

#[test]
fn forbidden_functions_1() {
    assert_eq!(
        errors(
            FORBIDDEN_FUNCTIONS,
            r#"{"error": false}"#,
            FORBIDDEN_FUNCTIONS_CODE
        ),
        []
    );
}

#[test]
fn forbidden_functions_2() {
    assert_eq!(
        errors(
            FORBIDDEN_FUNCTIONS,
            r#"{"forbiddenFunctions": ["sizeof"]}"#,
            FORBIDDEN_FUNCTIONS_CODE
        ),
        []
    );
}

const DEPRECATED_FUNCTIONS: &str =
    r"PHP_CodeSniffer\Standards\Generic\Sniffs\PHP\DeprecatedFunctionsSniff";

const DEPRECATED_FUNCTIONS_CODE: &str = "<?php\n$a = sizeof($b);\nmy_func(1);\n$o->my_func(1);\nprint 'x';\nvar_dump($a);\ncreate_function('', '');\n";

#[test]
fn deprecated_functions_0() {
    assert_eq!(
        errors(DEPRECATED_FUNCTIONS, r#"{}"#, DEPRECATED_FUNCTIONS_CODE),
        []
    );
}

#[test]
fn deprecated_functions_1() {
    assert_eq!(
        errors(
            DEPRECATED_FUNCTIONS,
            r#"{"forbiddenFunctions": {"my_func": null}}"#,
            DEPRECATED_FUNCTIONS_CODE
        ),
        [error(
            3,
            "Function my_func() has been deprecated",
            r"Deprecated"
        ),]
    );
}

#[test]
fn deprecated_functions_2() {
    assert_eq!(
        errors(
            DEPRECATED_FUNCTIONS,
            r#"{"error": false}"#,
            DEPRECATED_FUNCTIONS_CODE
        ),
        []
    );
}

const DISCOURAGED_FUNCTIONS: &str =
    r"PHP_CodeSniffer\Standards\Squiz\Sniffs\PHP\DiscouragedFunctionsSniff";

const DISCOURAGED_FUNCTIONS_CODE: &str = "<?php\n$a = sizeof($b);\nmy_func(1);\n$o->my_func(1);\nprint 'x';\nvar_dump($a);\ncreate_function('', '');\n";

#[test]
fn discouraged_functions_0() {
    assert_eq!(
        errors(
            DISCOURAGED_FUNCTIONS,
            r#"{"error": true}"#,
            DISCOURAGED_FUNCTIONS_CODE
        ),
        [error(
            6,
            "The use of function var_dump() is forbidden",
            r"PHP_CodeSniffer\Standards\Squiz\Sniffs\PHP\DiscouragedFunctionsSniff.Found"
        ),]
    );
}

#[test]
fn discouraged_functions_1() {
    assert_eq!(
        errors(
            DISCOURAGED_FUNCTIONS,
            r#"{"forbiddenFunctions": {"my_func": "x"}, "error": true}"#,
            DISCOURAGED_FUNCTIONS_CODE
        ),
        [error(
            3,
            "The use of function my_func() is forbidden; use x() instead",
            r"PHP_CodeSniffer\Standards\Squiz\Sniffs\PHP\DiscouragedFunctionsSniff.FoundWithAlternative"
        ),]
    );
}

#[test]
fn discouraged_functions_2() {
    assert_eq!(
        errors(
            DISCOURAGED_FUNCTIONS,
            r#"{"forbiddenFunctions": {"my_func": "x"}}"#,
            DISCOURAGED_FUNCTIONS_CODE
        ),
        []
    );
}

const UNNECESSARY_STRING_CONCAT: &str =
    r"PHP_CodeSniffer\Standards\Generic\Sniffs\Strings\UnnecessaryStringConcatSniff";

const UNNECESSARY_STRING_CONCAT_CODE: &str = "<?php\n$a = 'a' . 'b';\n$a = 'a'\n    . 'b';\n";

#[test]
fn unnecessary_string_concat_0() {
    assert_eq!(
        errors(
            UNNECESSARY_STRING_CONCAT,
            r#"{"allowMultiline": true}"#,
            UNNECESSARY_STRING_CONCAT_CODE
        ),
        [error(
            2,
            "String concat is not required here; use a single string instead",
            r"PHP_CodeSniffer\Standards\Generic\Sniffs\Strings\UnnecessaryStringConcatSniff.Found"
        ),]
    );
}

#[test]
fn unnecessary_string_concat_1() {
    assert_eq!(
        errors(
            UNNECESSARY_STRING_CONCAT,
            r#"{"allowMultiline": false}"#,
            UNNECESSARY_STRING_CONCAT_CODE
        ),
        [
            error(
                2,
                "String concat is not required here; use a single string instead",
                r"PHP_CodeSniffer\Standards\Generic\Sniffs\Strings\UnnecessaryStringConcatSniff.Found"
            ),
            error(
                4,
                "String concat is not required here; use a single string instead",
                r"PHP_CodeSniffer\Standards\Generic\Sniffs\Strings\UnnecessaryStringConcatSniff.Found"
            ),
        ]
    );
}

const ARBITRARY_PARENTHESES_SPACING: &str =
    r"PHP_CodeSniffer\Standards\Generic\Sniffs\WhiteSpace\ArbitraryParenthesesSpacingSniff";

const ARBITRARY_PARENTHESES_SPACING_CODE: &str =
    "<?php\n$a = ( $b + $c ) * ($d);\n$a = (\n    $b\n);\n";

#[test]
fn arbitrary_parentheses_spacing_0() {
    assert_eq!(
        fix(
            ARBITRARY_PARENTHESES_SPACING,
            r#"{"spacing": 1}"#,
            ARBITRARY_PARENTHESES_SPACING_CODE
        ),
        "<?php\n$a = ( $b + $c ) * ( $d );\n$a = ( $b );\n"
    );
}

#[test]
fn arbitrary_parentheses_spacing_1() {
    assert_eq!(
        fix(
            ARBITRARY_PARENTHESES_SPACING,
            r#"{"spacing": 1, "ignoreNewlines": true}"#,
            ARBITRARY_PARENTHESES_SPACING_CODE
        ),
        "<?php\n$a = ( $b + $c ) * ( $d );\n$a = (\n    $b\n);\n"
    );
}

#[test]
fn arbitrary_parentheses_spacing_2() {
    assert_eq!(
        fix(
            ARBITRARY_PARENTHESES_SPACING,
            r#"{"ignoreNewlines": true}"#,
            ARBITRARY_PARENTHESES_SPACING_CODE
        ),
        "<?php\n$a = ($b + $c) * ($d);\n$a = (\n    $b\n);\n"
    );
}

const SCOPE_INDENT: &str = r"PHP_CodeSniffer\Standards\Generic\Sniffs\WhiteSpace\ScopeIndentSniff";

const SCOPE_INDENT_CODE: &str = "<?php\nclass A\n{\n  public $a;\n        public $b;\n    function f()\n    {\n            if ($a) {\n          foo();\n            }\n    }\n}\n";

#[test]
fn scope_indent_0() {
    assert_eq!(
        fix(SCOPE_INDENT, r#"{"indent": 2}"#, SCOPE_INDENT_CODE),
        "<?php\nclass A\n{\n  public $a;\n        public $b;\n  function f()\n    {\n    if ($a) {\n          foo();\n    }\n  }\n}\n"
    );
}

#[test]
fn scope_indent_1() {
    assert_eq!(
        fix(SCOPE_INDENT, r#"{"exact": true}"#, SCOPE_INDENT_CODE),
        "<?php\nclass A\n{\n    public $a;\n    public $b;\n    function f()\n    {\n        if ($a) {\n            foo();\n        }\n    }\n}\n"
    );
}

#[test]
fn scope_indent_2() {
    assert_eq!(
        fix(SCOPE_INDENT, r#"{"tabIndent": true}"#, SCOPE_INDENT_CODE),
        "<?php\nclass A\n{\n\tpublic $a;\n        public $b;\n    function f()\n    {\n\t\tif ($a) {\n\t\t\tfoo();\n\t\t}\n    }\n}\n"
    );
}

#[test]
fn scope_indent_3() {
    assert_eq!(
        fix(
            SCOPE_INDENT,
            r#"{"exact": true, "tabIndent": true, "indent": 8}"#,
            SCOPE_INDENT_CODE
        ),
        "<?php\nclass A\n{\n\t\tpublic $a;\n        public $b;\n\t\tfunction f()\n\t\t{\n\t\t\t\tif ($a) {\n\t\t\t\t\t\tfoo();\n\t\t\t\t}\n\t\t}\n}\n"
    );
}

const PEAR_SCOPE_INDENT: &str =
    r"PHP_CodeSniffer\Standards\PEAR\Sniffs\WhiteSpace\ScopeIndentSniff";

const PEAR_SCOPE_INDENT_CODE: &str =
    "<?php\nswitch ($a) {\n    case 1:\n            x();\n      break;\n}\n";

#[test]
fn pear_scope_indent_0() {
    assert_eq!(
        fix(
            PEAR_SCOPE_INDENT,
            r#"{"indent": 2}"#,
            PEAR_SCOPE_INDENT_CODE
        ),
        "<?php\nswitch ($a) {\ncase 1:\n            x();\n      break;\n}\n"
    );
}

#[test]
fn pear_scope_indent_1() {
    assert_eq!(
        fix(
            PEAR_SCOPE_INDENT,
            r#"{"exact": true}"#,
            PEAR_SCOPE_INDENT_CODE
        ),
        "<?php\nswitch ($a) {\ncase 1:\n    x();\n      break;\n}\n"
    );
}

#[test]
fn pear_scope_indent_2() {
    assert_eq!(
        fix(
            PEAR_SCOPE_INDENT,
            r#"{"tabIndent": true}"#,
            PEAR_SCOPE_INDENT_CODE
        ),
        "<?php\nswitch ($a) {\ncase 1:\n            x();\n      break;\n}\n"
    );
}

const SPREAD_OPERATOR_SPACING_AFTER: &str =
    r"PHP_CodeSniffer\Standards\Generic\Sniffs\WhiteSpace\SpreadOperatorSpacingAfterSniff";

const SPREAD_OPERATOR_SPACING_AFTER_CODE: &str = "<?php\nfoo(...$a, ...  $b, ...\n    $c);\n";

#[test]
fn spread_operator_spacing_after_0() {
    assert_eq!(
        fix(
            SPREAD_OPERATOR_SPACING_AFTER,
            r#"{"spacing": 1}"#,
            SPREAD_OPERATOR_SPACING_AFTER_CODE
        ),
        "<?php\nfoo(... $a, ... $b, ... $c);\n"
    );
}

#[test]
fn spread_operator_spacing_after_1() {
    assert_eq!(
        fix(
            SPREAD_OPERATOR_SPACING_AFTER,
            r#"{"spacing": 1, "ignoreNewlines": true}"#,
            SPREAD_OPERATOR_SPACING_AFTER_CODE
        ),
        "<?php\nfoo(... $a, ... $b, ...\n    $c);\n"
    );
}

const MULTI_LINE_CONDITION: &str =
    r"PHP_CodeSniffer\Standards\PEAR\Sniffs\ControlStructures\MultiLineConditionSniff";

const MULTI_LINE_CONDITION_CODE: &str = "<?php\nif ($a\n  && $b\n        || $c\n) {\n}\n";

#[test]
fn multi_line_condition_0() {
    assert_eq!(
        fix(
            MULTI_LINE_CONDITION,
            r#"{"indent": 2}"#,
            MULTI_LINE_CONDITION_CODE
        ),
        "<?php\nif ($a\n  && $b\n  || $c\n) {\n}\n"
    );
}

#[test]
fn multi_line_condition_1() {
    assert_eq!(
        fix(
            MULTI_LINE_CONDITION,
            r#"{"indent": 8}"#,
            MULTI_LINE_CONDITION_CODE
        ),
        "<?php\nif ($a\n        && $b\n        || $c\n) {\n}\n"
    );
}

const MULTI_LINE_ASSIGNMENT: &str =
    r"PHP_CodeSniffer\Standards\PEAR\Sniffs\Formatting\MultiLineAssignmentSniff";

const MULTI_LINE_ASSIGNMENT_CODE: &str = "<?php\n$a\n    = 1;\n$b\n  = 2;\n$c =\n    3;\n";

#[test]
fn multi_line_assignment_0() {
    assert_eq!(
        errors(
            MULTI_LINE_ASSIGNMENT,
            r#"{"indent": 2}"#,
            MULTI_LINE_ASSIGNMENT_CODE
        ),
        [
            error(
                3,
                "Multi-line assignment not indented correctly; expected 2 spaces but found 4",
                r"PHP_CodeSniffer\Standards\PEAR\Sniffs\Formatting\MultiLineAssignmentSniff.Indent"
            ),
            error(
                6,
                "Multi-line assignments must have the equal sign on the second line",
                r"PHP_CodeSniffer\Standards\PEAR\Sniffs\Formatting\MultiLineAssignmentSniff.EqualSignLine"
            ),
        ]
    );
}

#[test]
fn multi_line_assignment_1() {
    assert_eq!(
        errors(
            MULTI_LINE_ASSIGNMENT,
            r#"{"indent": 4.0}"#,
            MULTI_LINE_ASSIGNMENT_CODE
        ),
        [
            error(
                5,
                "Multi-line assignment not indented correctly; expected 4 spaces but found 2",
                r"PHP_CodeSniffer\Standards\PEAR\Sniffs\Formatting\MultiLineAssignmentSniff.Indent"
            ),
            error(
                6,
                "Multi-line assignments must have the equal sign on the second line",
                r"PHP_CodeSniffer\Standards\PEAR\Sniffs\Formatting\MultiLineAssignmentSniff.EqualSignLine"
            ),
        ]
    );
}

const PEAR_FUNCTION_CALL_SIGNATURE: &str =
    r"PHP_CodeSniffer\Standards\PEAR\Sniffs\Functions\FunctionCallSignatureSniff";

const PEAR_FUNCTION_CALL_SIGNATURE_CODE: &str =
    "<?php\nfoo( $a, $b );\nfoo($a);\nbar(\n  $a,\n        $b, $c\n);\n    baz($a,\n        $b);\n";

#[test]
fn pear_function_call_signature_0() {
    assert_eq!(
        fix(
            PEAR_FUNCTION_CALL_SIGNATURE,
            r#"{"indent": 2}"#,
            PEAR_FUNCTION_CALL_SIGNATURE_CODE
        ),
        "<?php\nfoo($a, $b);\nfoo($a);\nbar(\n  $a,\n  $b, $c\n);\n    baz(\n      $a,\n      $b\n    );\n"
    );
}

#[test]
fn pear_function_call_signature_1() {
    assert_eq!(
        fix(
            PEAR_FUNCTION_CALL_SIGNATURE,
            r#"{"allowMultipleArguments": false}"#,
            PEAR_FUNCTION_CALL_SIGNATURE_CODE
        ),
        "<?php\nfoo($a, $b);\nfoo($a);\nbar(\n    $a,\n    $b,\n    $c\n);\n    baz(\n        $a,\n        $b\n    );\n"
    );
}

#[test]
fn pear_function_call_signature_2() {
    assert_eq!(
        fix(
            PEAR_FUNCTION_CALL_SIGNATURE,
            r#"{"requiredSpacesAfterOpen": 1, "requiredSpacesBeforeClose": 2}"#,
            PEAR_FUNCTION_CALL_SIGNATURE_CODE
        ),
        "<?php\nfoo( $a, $b  );\nfoo( $a  );\nbar(\n    $a,\n    $b, $c\n);\n    baz(\n        $a,\n        $b\n    );\n"
    );
}

const PSR2_FUNCTION_CALL_SIGNATURE: &str =
    r"PHP_CodeSniffer\Standards\PSR2\Sniffs\Methods\FunctionCallSignatureSniff";

const PSR2_FUNCTION_CALL_SIGNATURE_CODE: &str =
    "<?php\nfoo( $a, $b );\nfoo($a);\nbar(\n  $a,\n        $b, $c\n);\n    baz($a,\n        $b);\n";

#[test]
fn psr2_function_call_signature_0() {
    assert_eq!(
        fix(
            PSR2_FUNCTION_CALL_SIGNATURE,
            r#"{"indent": 2}"#,
            PSR2_FUNCTION_CALL_SIGNATURE_CODE
        ),
        "<?php\nfoo($a, $b);\nfoo($a);\nbar(\n  $a,\n  $b,\n  $c\n);\n    baz(\n      $a,\n      $b\n    );\n"
    );
}

#[test]
fn psr2_function_call_signature_1() {
    assert_eq!(
        fix(
            PSR2_FUNCTION_CALL_SIGNATURE,
            r#"{"allowMultipleArguments": true}"#,
            PSR2_FUNCTION_CALL_SIGNATURE_CODE
        ),
        "<?php\nfoo($a, $b);\nfoo($a);\nbar(\n    $a,\n    $b, $c\n);\n    baz(\n        $a,\n        $b\n    );\n"
    );
}

#[test]
fn psr2_function_call_signature_2() {
    assert_eq!(
        fix(
            PSR2_FUNCTION_CALL_SIGNATURE,
            r#"{"requiredSpacesAfterOpen": 1, "requiredSpacesBeforeClose": 2}"#,
            PSR2_FUNCTION_CALL_SIGNATURE_CODE
        ),
        "<?php\nfoo( $a, $b  );\nfoo( $a  );\nbar(\n    $a,\n    $b,\n    $c\n);\n    baz(\n        $a,\n        $b\n    );\n"
    );
}

const PEAR_FUNCTION_DECLARATION: &str =
    r"PHP_CodeSniffer\Standards\PEAR\Sniffs\Functions\FunctionDeclarationSniff";

const PEAR_FUNCTION_DECLARATION_CODE: &str = "<?php\nfunction a($x,\n  $y,\n        $z)\n{\n}\n$f = function (\n  $a\n) use (\n            $d\n) {\n};\n";

#[test]
fn pear_function_declaration_0() {
    assert_eq!(
        fix(
            PEAR_FUNCTION_DECLARATION,
            r#"{"indent": 2}"#,
            PEAR_FUNCTION_DECLARATION_CODE
        ),
        "<?php\nfunction a($x,\n  $y,\n  $z\n) {\n}\n$f = function (\n  $a\n) use (\n  $d\n) {\n};\n"
    );
}

#[test]
fn pear_function_declaration_1() {
    assert_eq!(
        fix(
            PEAR_FUNCTION_DECLARATION,
            r#"{"indent": 8}"#,
            PEAR_FUNCTION_DECLARATION_CODE
        ),
        "<?php\nfunction a($x,\n        $y,\n        $z\n) {\n}\n$f = function (\n        $a\n) use (\n        $d\n) {\n};\n"
    );
}

const MULTI_LINE_FUNCTION_DECLARATION: &str =
    r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Functions\MultiLineFunctionDeclarationSniff";

const MULTI_LINE_FUNCTION_DECLARATION_CODE: &str = "<?php\nfunction a($x,\n  $y,\n        $z)\n{\n}\n$f = function (\n  $a\n) use (\n            $d\n) {\n};\n";

#[test]
fn multi_line_function_declaration_0() {
    assert_eq!(
        fix(
            MULTI_LINE_FUNCTION_DECLARATION,
            r#"{"indent": 2}"#,
            MULTI_LINE_FUNCTION_DECLARATION_CODE
        ),
        "<?php\nfunction a(\n  $x,\n  $y,\n  $z\n) {\n}\n$f = function (\n  $a\n) use (\n  $d\n) {\n};\n"
    );
}

#[test]
fn multi_line_function_declaration_1() {
    assert_eq!(
        fix(
            MULTI_LINE_FUNCTION_DECLARATION,
            r#"{"indent": 8}"#,
            MULTI_LINE_FUNCTION_DECLARATION_CODE
        ),
        "<?php\nfunction a(\n        $x,\n        $y,\n        $z\n) {\n}\n$f = function (\n        $a\n) use (\n        $d\n) {\n};\n"
    );
}

const OBJECT_OPERATOR_INDENT: &str =
    r"PHP_CodeSniffer\Standards\PEAR\Sniffs\WhiteSpace\ObjectOperatorIndentSniff";

const OBJECT_OPERATOR_INDENT_CODE: &str =
    "<?php\n$a->b()\n  ->c()\n        ->d()\n            ->e()\n    ->f();\n";

#[test]
fn object_operator_indent_0() {
    assert_eq!(
        fix(
            OBJECT_OPERATOR_INDENT,
            r#"{"indent": 2}"#,
            OBJECT_OPERATOR_INDENT_CODE
        ),
        "<?php\n$a->b()\n  ->c()\n  ->d()\n  ->e()\n  ->f();\n"
    );
}

#[test]
fn object_operator_indent_1() {
    assert_eq!(
        fix(
            OBJECT_OPERATOR_INDENT,
            r#"{"multilevel": true}"#,
            OBJECT_OPERATOR_INDENT_CODE
        ),
        "<?php\n$a->b()\n    ->c()\n        ->d()\n            ->e()\n        ->f();\n"
    );
}

#[test]
fn object_operator_indent_2() {
    assert_eq!(
        fix(
            OBJECT_OPERATOR_INDENT,
            r#"{"multilevel": true, "indent": 2}"#,
            OBJECT_OPERATOR_INDENT_CODE
        ),
        "<?php\n$a->b()\n  ->c()\n    ->d()\n      ->e()\n    ->f();\n"
    );
}

const SCOPE_CLOSING_BRACE: &str =
    r"PHP_CodeSniffer\Standards\PEAR\Sniffs\WhiteSpace\ScopeClosingBraceSniff";

const SCOPE_CLOSING_BRACE_CODE: &str = "<?php\nswitch ($x) {\n    case 1:\n        foo();\n    break;\n    default:\n        baz();\n            break;\n}\n";

#[test]
fn scope_closing_brace_0() {
    assert_eq!(
        fix(
            SCOPE_CLOSING_BRACE,
            r#"{"indent": 2}"#,
            SCOPE_CLOSING_BRACE_CODE
        ),
        "<?php\nswitch ($x) {\n    case 1:\n        foo();\n      break;\n    default:\n        baz();\n      break;\n}\n"
    );
}

#[test]
fn scope_closing_brace_1() {
    assert_eq!(
        fix(
            SCOPE_CLOSING_BRACE,
            r#"{"indent": 8}"#,
            SCOPE_CLOSING_BRACE_CODE
        ),
        "<?php\nswitch ($x) {\n    case 1:\n        foo();\n            break;\n    default:\n        baz();\n            break;\n}\n"
    );
}

const ANON_CLASS_DECLARATION: &str =
    r"PHP_CodeSniffer\Standards\PSR12\Sniffs\Classes\AnonClassDeclarationSniff";

const ANON_CLASS_DECLARATION_CODE: &str = "<?php\nclass A implements\n  B,\n          C\n{\n}\n$o = new class(\n  $a,\n          $b\n) implements\n  D,\n          E {\n};\n";

#[test]
fn anon_class_declaration_0() {
    assert_eq!(
        fix(
            ANON_CLASS_DECLARATION,
            r#"{"indent": 2}"#,
            ANON_CLASS_DECLARATION_CODE
        ),
        "<?php\nclass A implements\n  B,\n          C\n{\n}\n$o = new class (\n  $a,\n  $b\n) implements\n  D,\n  E\n{\n};\n"
    );
}

#[test]
fn anon_class_declaration_1() {
    assert_eq!(
        fix(
            ANON_CLASS_DECLARATION,
            r#"{"indent": 8}"#,
            ANON_CLASS_DECLARATION_CODE
        ),
        "<?php\nclass A implements\n  B,\n          C\n{\n}\n$o = new class (\n        $a,\n        $b\n) implements\n        D,\n        E\n{\n};\n"
    );
}

const PSR2_CLASS_DECLARATION: &str =
    r"PHP_CodeSniffer\Standards\PSR2\Sniffs\Classes\ClassDeclarationSniff";

const PSR2_CLASS_DECLARATION_CODE: &str = "<?php\nclass A implements\n  B,\n          C\n{\n}\n$o = new class(\n  $a,\n          $b\n) implements\n  D,\n          E {\n};\n";

#[test]
fn psr2_class_declaration_0() {
    assert_eq!(
        fix(
            PSR2_CLASS_DECLARATION,
            r#"{"indent": 2}"#,
            PSR2_CLASS_DECLARATION_CODE
        ),
        "<?php\nclass A implements\n  B,\n  C\n{\n}\n$o = new class(\n  $a,\n          $b\n) implements\n  D,\n          E {\n};\n"
    );
}

#[test]
fn psr2_class_declaration_1() {
    assert_eq!(
        fix(
            PSR2_CLASS_DECLARATION,
            r#"{"indent": 8}"#,
            PSR2_CLASS_DECLARATION_CODE
        ),
        "<?php\nclass A implements\n        B,\n        C\n{\n}\n$o = new class(\n  $a,\n          $b\n) implements\n  D,\n          E {\n};\n"
    );
}

const SQUIZ_CLASS_DECLARATION: &str =
    r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Classes\ClassDeclarationSniff";

const SQUIZ_CLASS_DECLARATION_CODE: &str = "<?php\nclass A implements\n  B,\n          C\n{\n}\n$o = new class(\n  $a,\n          $b\n) implements\n  D,\n          E {\n};\n";

#[test]
fn squiz_class_declaration_0() {
    assert_eq!(
        fix(
            SQUIZ_CLASS_DECLARATION,
            r#"{"indent": 2}"#,
            SQUIZ_CLASS_DECLARATION_CODE
        ),
        "<?php\nclass A implements\n  B,\n  C\n{\n}\n\n$o = new class(\n  $a,\n          $b\n) implements\n  D,\n          E {\n};\n"
    );
}

#[test]
fn squiz_class_declaration_1() {
    assert_eq!(
        fix(
            SQUIZ_CLASS_DECLARATION,
            r#"{"indent": 8}"#,
            SQUIZ_CLASS_DECLARATION_CODE
        ),
        "<?php\nclass A implements\n        B,\n        C\n{\n}\n\n$o = new class(\n  $a,\n          $b\n) implements\n  D,\n          E {\n};\n"
    );
}

const BOOLEAN_OPERATOR_PLACEMENT: &str =
    r"PHP_CodeSniffer\Standards\PSR12\Sniffs\ControlStructures\BooleanOperatorPlacementSniff";

const BOOLEAN_OPERATOR_PLACEMENT_CODE: &str = "<?php\nif ($a\n    && $b\n    || $c\n) {\n}\nif ($a &&\n    $b ||\n    $c\n) {\n}\nif ($a\n    && $b ||\n    $c\n) {\n}\n";

#[test]
fn boolean_operator_placement_0() {
    assert_eq!(
        fix(
            BOOLEAN_OPERATOR_PLACEMENT,
            r#"{"allowOnly": "first"}"#,
            BOOLEAN_OPERATOR_PLACEMENT_CODE
        ),
        "<?php\nif ($a\n    && $b\n    || $c\n) {\n}\nif ($a\n    && $b\n    || $c\n) {\n}\nif ($a\n    && $b\n    || $c\n) {\n}\n"
    );
}

#[test]
fn boolean_operator_placement_1() {
    assert_eq!(
        fix(
            BOOLEAN_OPERATOR_PLACEMENT,
            r#"{"allowOnly": "last"}"#,
            BOOLEAN_OPERATOR_PLACEMENT_CODE
        ),
        "<?php\nif ($a &&\n    $b ||\n    $c\n) {\n}\nif ($a &&\n    $b ||\n    $c\n) {\n}\nif ($a &&\n    $b ||\n    $c\n) {\n}\n"
    );
}

#[test]
fn boolean_operator_placement_2() {
    assert_eq!(
        fix(
            BOOLEAN_OPERATOR_PLACEMENT,
            r#"{"allowOnly": "other"}"#,
            BOOLEAN_OPERATOR_PLACEMENT_CODE
        ),
        "<?php\nif ($a\n    && $b\n    || $c\n) {\n}\nif ($a &&\n    $b ||\n    $c\n) {\n}\nif ($a\n    && $b\n    || $c\n) {\n}\n"
    );
}

const PSR12_CONTROL_STRUCTURE_SPACING: &str =
    r"PHP_CodeSniffer\Standards\PSR12\Sniffs\ControlStructures\ControlStructureSpacingSniff";

const PSR12_CONTROL_STRUCTURE_SPACING_CODE: &str =
    "<?php\nif ($a\n  && $b) {\n}\n    while (\n        $a\n          && $b\n    ) {\n    }\n";

#[test]
fn psr12_control_structure_spacing_0() {
    assert_eq!(
        fix(
            PSR12_CONTROL_STRUCTURE_SPACING,
            r#"{"indent": 2}"#,
            PSR12_CONTROL_STRUCTURE_SPACING_CODE
        ),
        "<?php\nif (\n  $a\n  && $b\n) {\n}\n    while (\n        $a\n          && $b\n    ) {\n    }\n"
    );
}

#[test]
fn psr12_control_structure_spacing_1() {
    assert_eq!(
        fix(
            PSR12_CONTROL_STRUCTURE_SPACING,
            r#"{"indent": 8}"#,
            PSR12_CONTROL_STRUCTURE_SPACING_CODE
        ),
        "<?php\nif (\n        $a\n        && $b\n) {\n}\n    while (\n            $a\n            && $b\n    ) {\n    }\n"
    );
}

const COMPOUND_NAMESPACE_DEPTH: &str =
    r"PHP_CodeSniffer\Standards\PSR12\Sniffs\Namespaces\CompoundNamespaceDepthSniff";

const COMPOUND_NAMESPACE_DEPTH_CODE: &str = "<?php\nuse A\\{B, C\\D, E\\F\\G, H\\I\\J\\K};\n";

#[test]
fn compound_namespace_depth_0() {
    assert_eq!(
        errors(
            COMPOUND_NAMESPACE_DEPTH,
            r#"{"maxDepth": 1}"#,
            COMPOUND_NAMESPACE_DEPTH_CODE
        ),
        [
            error(
                2,
                "Compound namespaces cannot have a depth more than 1",
                r"PHP_CodeSniffer\Standards\PSR12\Sniffs\Namespaces\CompoundNamespaceDepthSniff.TooDeep"
            ),
            error(
                2,
                "Compound namespaces cannot have a depth more than 1",
                r"PHP_CodeSniffer\Standards\PSR12\Sniffs\Namespaces\CompoundNamespaceDepthSniff.TooDeep"
            ),
            error(
                2,
                "Compound namespaces cannot have a depth more than 1",
                r"PHP_CodeSniffer\Standards\PSR12\Sniffs\Namespaces\CompoundNamespaceDepthSniff.TooDeep"
            ),
        ]
    );
}

#[test]
fn compound_namespace_depth_1() {
    assert_eq!(
        errors(
            COMPOUND_NAMESPACE_DEPTH,
            r#"{"maxDepth": 3}"#,
            COMPOUND_NAMESPACE_DEPTH_CODE
        ),
        [error(
            2,
            "Compound namespaces cannot have a depth more than 3",
            r"PHP_CodeSniffer\Standards\PSR12\Sniffs\Namespaces\CompoundNamespaceDepthSniff.TooDeep"
        ),]
    );
}

const PSR2_CONTROL_STRUCTURE_SPACING: &str =
    r"PHP_CodeSniffer\Standards\PSR2\Sniffs\ControlStructures\ControlStructureSpacingSniff";

const PSR2_CONTROL_STRUCTURE_SPACING_CODE: &str =
    "<?php\nif ( $a ) {\n}\nwhile ($a) {\n}\nforeach (  $a as $b  ) {\n}\nif (\n    $a\n) {\n}\n";

#[test]
fn psr2_control_structure_spacing_0() {
    assert_eq!(
        fix(
            PSR2_CONTROL_STRUCTURE_SPACING,
            r#"{"requiredSpacesAfterOpen": 1, "requiredSpacesBeforeClose": 1}"#,
            PSR2_CONTROL_STRUCTURE_SPACING_CODE
        ),
        "<?php\nif ( $a ) {\n}\nwhile ( $a ) {\n}\nforeach ( $a as $b ) {\n}\nif ( $a\n) {\n}\n"
    );
}

#[test]
fn psr2_control_structure_spacing_1() {
    assert_eq!(
        fix(
            PSR2_CONTROL_STRUCTURE_SPACING,
            r#"{"requiredSpacesAfterOpen": 2}"#,
            PSR2_CONTROL_STRUCTURE_SPACING_CODE
        ),
        "<?php\nif (  $a) {\n}\nwhile (  $a) {\n}\nforeach (  $a as $b) {\n}\nif (  $a\n) {\n}\n"
    );
}

#[test]
fn psr2_control_structure_spacing_2() {
    assert_eq!(
        fix(
            PSR2_CONTROL_STRUCTURE_SPACING,
            r#"{"requiredSpacesBeforeClose": 2}"#,
            PSR2_CONTROL_STRUCTURE_SPACING_CODE
        ),
        "<?php\nif ($a  ) {\n}\nwhile ($a  ) {\n}\nforeach ($a as $b  ) {\n}\nif ($a\n) {\n}\n"
    );
}

const PSR2_SWITCH_DECLARATION: &str =
    r"PHP_CodeSniffer\Standards\PSR2\Sniffs\ControlStructures\SwitchDeclarationSniff";

const PSR2_SWITCH_DECLARATION_CODE: &str = "<?php\nswitch ($a) {\n    case 1:\n        foo();\n        break;\n  CASE  2 :\n    bar();\n            break;\n    default: baz(); break;\n}\n";

#[test]
fn psr2_switch_declaration_0() {
    assert_eq!(
        fix(
            PSR2_SWITCH_DECLARATION,
            r#"{"indent": 2}"#,
            PSR2_SWITCH_DECLARATION_CODE
        ),
        "<?php\nswitch ($a) {\n    case 1:\n        foo();\n      break;\n  case 2:\n    bar();\n    break;\n    default: \n    baz();\n      break;\n}\n"
    );
}

#[test]
fn psr2_switch_declaration_1() {
    assert_eq!(
        fix(
            PSR2_SWITCH_DECLARATION,
            r#"{"indent": 8}"#,
            PSR2_SWITCH_DECLARATION_CODE
        ),
        "<?php\nswitch ($a) {\n    case 1:\n        foo();\n            break;\n  case 2:\n    bar();\n          break;\n    default: \n                baz();\n            break;\n}\n"
    );
}

const SQUIZ_SWITCH_DECLARATION: &str =
    r"PHP_CodeSniffer\Standards\Squiz\Sniffs\ControlStructures\SwitchDeclarationSniff";

const SQUIZ_SWITCH_DECLARATION_CODE: &str = "<?php\nswitch ($a) {\n    case 1:\n        foo();\n        break;\n  CASE  2 :\n    bar();\n            break;\n    default: baz(); break;\n}\n";

#[test]
fn squiz_switch_declaration_0() {
    assert_eq!(
        fix(
            SQUIZ_SWITCH_DECLARATION,
            r#"{"indent": 2}"#,
            SQUIZ_SWITCH_DECLARATION_CODE
        ),
        "<?php\nswitch ($a) {\n  case 1:\n        foo();\n  break;\n\n  case 2:\n    bar();\n  break;\n\n  default:\n    baz();\n  break;\n}\n"
    );
}

#[test]
fn squiz_switch_declaration_1() {
    assert_eq!(
        fix(
            SQUIZ_SWITCH_DECLARATION,
            r#"{"indent": 8}"#,
            SQUIZ_SWITCH_DECLARATION_CODE
        ),
        "<?php\nswitch ($a) {\n        case 1:\n        foo();\n        break;\n\n        case 2:\n    bar();\n        break;\n\n        default:\n                baz();\n        break;\n}\n"
    );
}

const LONG_CONDITION_CLOSING_COMMENT: &str =
    r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Commenting\LongConditionClosingCommentSniff";

const LONG_CONDITION_CLOSING_COMMENT_CODE: &str = "<?php\nif ($a) {\n    foo();\n    foo();\n    foo();\n    foo();\n    foo();\n    foo();\n}\nwhile ($b) {\n    bar();\n    bar();\n    bar();\n}//end while\n";

#[test]
fn long_condition_closing_comment_0() {
    assert_eq!(
        fix(
            LONG_CONDITION_CLOSING_COMMENT,
            r#"{"lineLimit": 5}"#,
            LONG_CONDITION_CLOSING_COMMENT_CODE
        ),
        "<?php\nif ($a) {\n    foo();\n    foo();\n    foo();\n    foo();\n    foo();\n    foo();\n}//end if\nwhile ($b) {\n    bar();\n    bar();\n    bar();\n}//end while\n"
    );
}

#[test]
fn long_condition_closing_comment_1() {
    assert_eq!(
        fix(
            LONG_CONDITION_CLOSING_COMMENT,
            r#"{"lineLimit": 3, "commentFormat": "// end %s"}"#,
            LONG_CONDITION_CLOSING_COMMENT_CODE
        ),
        "<?php\nif ($a) {\n    foo();\n    foo();\n    foo();\n    foo();\n    foo();\n    foo();\n}// end if\nwhile ($b) {\n    bar();\n    bar();\n    bar();\n}// end while\n"
    );
}

#[test]
fn long_condition_closing_comment_2() {
    assert_eq!(
        fix(
            LONG_CONDITION_CLOSING_COMMENT,
            r#"{"commentFormat": "/* %s */"}"#,
            LONG_CONDITION_CLOSING_COMMENT_CODE
        ),
        "<?php\nif ($a) {\n    foo();\n    foo();\n    foo();\n    foo();\n    foo();\n    foo();\n}\nwhile ($b) {\n    bar();\n    bar();\n    bar();\n}/* while */\n"
    );
}

const CONTROL_SIGNATURE: &str =
    r"PHP_CodeSniffer\Standards\Squiz\Sniffs\ControlStructures\ControlSignatureSniff";

const CONTROL_SIGNATURE_CODE: &str = "<?php\nif ($a):\n    foo();\nelseif ($b)  :\n    bar();\nelse:\n    baz();\nendif;\nif ($a){\n}else{\n}\nwhile ($c) // c\n:\nendwhile;\n";

#[test]
fn control_signature_0() {
    assert_eq!(
        fix(
            CONTROL_SIGNATURE,
            r#"{"requiredSpacesBeforeColon": 0}"#,
            CONTROL_SIGNATURE_CODE
        ),
        "<?php\nif ($a):\n    foo();\nelseif ($b):\n    bar();\nelse:\n    baz();\nendif;\nif ($a) {\n} else {\n}\nwhile ($c): // c\nendwhile;\n"
    );
}

#[test]
fn control_signature_1() {
    assert_eq!(
        fix(
            CONTROL_SIGNATURE,
            r#"{"requiredSpacesBeforeColon": 2}"#,
            CONTROL_SIGNATURE_CODE
        ),
        "<?php\nif ($a)  :\n    foo();\nelseif ($b)  :\n    bar();\nelse  :\n    baz();\nendif;\nif ($a) {\n} else {\n}\nwhile ($c)  : // c\nendwhile;\n"
    );
}

const FOR_EACH_LOOP_DECLARATION: &str =
    r"PHP_CodeSniffer\Standards\Squiz\Sniffs\ControlStructures\ForEachLoopDeclarationSniff";

const FOR_EACH_LOOP_DECLARATION_CODE: &str = "<?php\nforeach ( $a AS $k=>$v ) {\n}\nforeach ($a as $b) {\n}\nforeach (\n    $a as $b\n) {\n}\n";

#[test]
fn for_each_loop_declaration_0() {
    assert_eq!(
        fix(
            FOR_EACH_LOOP_DECLARATION,
            r#"{"requiredSpacesAfterOpen": 1, "requiredSpacesBeforeClose": 1}"#,
            FOR_EACH_LOOP_DECLARATION_CODE
        ),
        "<?php\nforeach ( $a as $k => $v ) {\n}\nforeach ( $a as $b ) {\n}\nforeach ( \n    $a as $b\n ) {\n}\n"
    );
}

#[test]
fn for_each_loop_declaration_1() {
    assert_eq!(
        fix(
            FOR_EACH_LOOP_DECLARATION,
            r#"{"requiredSpacesAfterOpen": 2}"#,
            FOR_EACH_LOOP_DECLARATION_CODE
        ),
        "<?php\nforeach (  $a as $k => $v) {\n}\nforeach (  $a as $b) {\n}\nforeach (  \n    $a as $b) {\n}\n"
    );
}

#[test]
fn for_each_loop_declaration_2() {
    assert_eq!(
        fix(
            FOR_EACH_LOOP_DECLARATION,
            r#"{"requiredSpacesBeforeClose": 2}"#,
            FOR_EACH_LOOP_DECLARATION_CODE
        ),
        "<?php\nforeach ($a as $k => $v  ) {\n}\nforeach ($a as $b  ) {\n}\nforeach ($a as $b\n  ) {\n}\n"
    );
}

const FOR_LOOP_DECLARATION: &str =
    r"PHP_CodeSniffer\Standards\Squiz\Sniffs\ControlStructures\ForLoopDeclarationSniff";

const FOR_LOOP_DECLARATION_CODE: &str = "<?php\nfor ( $i = 0;$i < 1 ; $i++ ) {\n}\nfor ($i = 0; $i < 1; $i++) {\n}\nfor (\n    $i = 0;\n    $i < 1;\n    $i++\n) {\n}\n";

#[test]
fn for_loop_declaration_0() {
    assert_eq!(
        fix(
            FOR_LOOP_DECLARATION,
            r#"{"requiredSpacesAfterOpen": 1, "requiredSpacesBeforeClose": 1}"#,
            FOR_LOOP_DECLARATION_CODE
        ),
        "<?php\nfor ( $i = 0; $i < 1; $i++ ) {\n}\nfor ( $i = 0; $i < 1; $i++ ) {\n}\nfor ( $i = 0; $i < 1; $i++ ) {\n}\n"
    );
}

#[test]
fn for_loop_declaration_1() {
    assert_eq!(
        fix(
            FOR_LOOP_DECLARATION,
            r#"{"ignoreNewlines": true}"#,
            FOR_LOOP_DECLARATION_CODE
        ),
        "<?php\nfor ($i = 0; $i < 1; $i++) {\n}\nfor ($i = 0; $i < 1; $i++) {\n}\nfor (\n    $i = 0;\n    $i < 1;\n    $i++\n) {\n}\n"
    );
}

#[test]
fn for_loop_declaration_2() {
    assert_eq!(
        fix(
            FOR_LOOP_DECLARATION,
            r#"{"requiredSpacesAfterOpen": 2, "requiredSpacesBeforeClose": 1, "ignoreNewlines": true}"#,
            FOR_LOOP_DECLARATION_CODE
        ),
        "<?php\nfor (  $i = 0; $i < 1; $i++ ) {\n}\nfor (  $i = 0; $i < 1; $i++ ) {\n}\nfor (\n    $i = 0;\n    $i < 1;\n    $i++\n) {\n}\n"
    );
}

const FUNCTION_DECLARATION_ARGUMENT_SPACING: &str =
    r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Functions\FunctionDeclarationArgumentSpacingSniff";

const FUNCTION_DECLARATION_ARGUMENT_SPACING_CODE: &str = "<?php\nfunction a( $x,$y=1  ,  int $z  =  2 ) {}\n$f = fn($a = 1) => $a;\nfunction b(\n    $x=1\n) {}\n";

#[test]
fn function_declaration_argument_spacing_0() {
    assert_eq!(
        fix(
            FUNCTION_DECLARATION_ARGUMENT_SPACING,
            r#"{"equalsSpacing": 1}"#,
            FUNCTION_DECLARATION_ARGUMENT_SPACING_CODE
        ),
        "<?php\nfunction a($x, $y = 1, int $z = 2) {}\n$f = fn($a = 1) => $a;\nfunction b(\n    $x = 1\n) {}\n"
    );
}

#[test]
fn function_declaration_argument_spacing_1() {
    assert_eq!(
        fix(
            FUNCTION_DECLARATION_ARGUMENT_SPACING,
            r#"{"requiredSpacesAfterOpen": 1, "requiredSpacesBeforeClose": 1}"#,
            FUNCTION_DECLARATION_ARGUMENT_SPACING_CODE
        ),
        "<?php\nfunction a( $x, $y=1, int $z=2 ) {}\n$f = fn( $a=1 ) => $a;\nfunction b(\n    $x=1\n) {}\n"
    );
}

#[test]
fn function_declaration_argument_spacing_2() {
    assert_eq!(
        fix(
            FUNCTION_DECLARATION_ARGUMENT_SPACING,
            r#"{"equalsSpacing": 2, "requiredSpacesAfterOpen": 2}"#,
            FUNCTION_DECLARATION_ARGUMENT_SPACING_CODE
        ),
        "<?php\nfunction a(  $x, $y  =  1, int $z  =  2) {}\n$f = fn(  $a  =  1) => $a;\nfunction b(\n    $x  =  1\n) {}\n"
    );
}

const CONCATENATION_SPACING: &str =
    r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Strings\ConcatenationSpacingSniff";

const CONCATENATION_SPACING_CODE: &str =
    "<?php\n$a = $b . $c;\n$a = $b.$c;\n$a = $b\n    . $c  .  1;\n";

#[test]
fn concatenation_spacing_0() {
    assert_eq!(
        fix(
            CONCATENATION_SPACING,
            r#"{"spacing": 1}"#,
            CONCATENATION_SPACING_CODE
        ),
        // as PHP: the line break before the operator stays
        "<?php\n$a = $b . $c;\n$a = $b . $c;\n$a = $b\n . $c . 1;\n"
    );
}

#[test]
fn concatenation_spacing_1() {
    assert_eq!(
        fix(
            CONCATENATION_SPACING,
            r#"{"ignoreNewlines": true}"#,
            CONCATENATION_SPACING_CODE
        ),
        "<?php\n$a = $b.$c;\n$a = $b.$c;\n$a = $b\n    .$c.(1);\n"
    );
}

#[test]
fn concatenation_spacing_2() {
    assert_eq!(
        fix(
            CONCATENATION_SPACING,
            r#"{"spacing": 1, "ignoreNewlines": true}"#,
            CONCATENATION_SPACING_CODE
        ),
        "<?php\n$a = $b . $c;\n$a = $b . $c;\n$a = $b\n    . $c . 1;\n"
    );
}
