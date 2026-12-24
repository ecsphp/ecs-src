//! Array, argument and attribute rules on the shapes PHP ECS leaves; the
//! expected code comes from PHP ECS.

use ecs_rust::ecs_config::read;
use ecs_rust::stream::Stream;

fn fix(classes: &[&str], code: &str) -> String {
    let rules: Vec<String> = classes
        .iter()
        .map(|class| {
            format!(
                r#"{{"class": "{}", "config": {{}}}}"#,
                class.replace('\\', "\\\\")
            )
        })
        .collect();
    let config = read(&format!(r#"{{"rules": [{}]}}"#, rules.join(", "))).unwrap();
    let mut s = Stream::from_source(code.as_bytes());
    for fixer in &config.fixers {
        let _ = fixer.is_candidate(&s) && fixer.fix(&mut s);
        s.clear_empty_tokens();
    }
    String::from_utf8(s.render()).unwrap()
}

/// ArrayListItemNewlineFixer only breaks after the commas, the other rules do
/// the brackets, the indentation and the trailing comma
#[test]
fn list_item_alone() {
    assert_eq!(
        fix(
            &[r"Symplify\CodingStandard\Fixer\ArrayNotation\ArrayListItemNewlineFixer",],
            r#"<?php
$a = ['x' => 1, 'y' => 2];
$b = ['x' => 1];
"#,
        ),
        r#"<?php
$a = ['x' => 1,
'y' => 2];
$b = ['x' => 1];
"#
    );
}

/// an array that starts with an array keeps its "[["; the nested one does not move the end of the outer one
#[test]
fn nested_first_item() {
    assert_eq!(
        fix(
            &[
                r"Symplify\CodingStandard\Fixer\ArrayNotation\ArrayListItemNewlineFixer",
                r"Symplify\CodingStandard\Fixer\ArrayNotation\ArrayOpenerAndCloserNewlineFixer",
                r"PhpCsFixer\Fixer\Whitespace\ArrayIndentationFixer",
                r"PhpCsFixer\Fixer\ControlStructure\TrailingCommaInMultilineFixer",
            ],
            r#"<?php
[$keys, $values] = Arr::divide([['one' => 1, 2 => 'second'], 1 => 'one']);
"#,
        ),
        r#"<?php
[$keys, $values] = Arr::divide([[
    'one' => 1,
    2 => 'second',
],
    1 => 'one']);
"#
    );
}

/// the outer list has no keys, so only the nested arrays break
#[test]
fn nested_list_of_objects() {
    assert_eq!(
        fix(
            &[
                r"Symplify\CodingStandard\Fixer\ArrayNotation\ArrayListItemNewlineFixer",
                r"Symplify\CodingStandard\Fixer\ArrayNotation\ArrayOpenerAndCloserNewlineFixer",
                r"PhpCsFixer\Fixer\Whitespace\ArrayIndentationFixer",
                r"PhpCsFixer\Fixer\ControlStructure\TrailingCommaInMultilineFixer",
                r"Symplify\CodingStandard\Fixer\ArrayNotation\StandaloneLineInMultilineArrayFixer",
            ],
            r#"<?php
$c = new $collection([(object) ['foo' => 10], (object) ['foo' => 20], (object) ['foo' => null]]);
"#,
        ),
        r#"<?php
$c = new $collection([(object) [
    'foo' => 10,
], (object) [
    'foo' => 20,
], (object) [
    'foo' => null,
]]);
"#
    );
}

/// the brackets stay when the first item is an array
#[test]
fn opener_after_array() {
    assert_eq!(
        fix(
            &[r"Symplify\CodingStandard\Fixer\ArrayNotation\ArrayOpenerAndCloserNewlineFixer",],
            r#"<?php
$a = [['k' => 1], 'm' => 2];
$b = ['k' => 1, 'm' => 2];
"#,
        ),
        r#"<?php
$a = [[
'k' => 1
], 'm' => 2];
$b = [
'k' => 1, 'm' => 2
];
"#
    );
}

/// a nested destructuring target is no array
#[test]
fn destructuring_nested() {
    assert_eq!(
        fix(
            &[
                r"Symplify\CodingStandard\Fixer\ArrayNotation\ArrayOpenerAndCloserNewlineFixer",
                r"Symplify\CodingStandard\Fixer\ArrayNotation\ArrayListItemNewlineFixer",
            ],
            r#"<?php
[$con, , ['event' => $event]] = $registrations[$group[0]];
"#,
        ),
        r#"<?php
[$con, , ['event' => $event]] = $registrations[$group[0]];
"#
    );
}

/// the line break goes after the "[" of a nested first item
#[test]
fn standalone_nested_opener() {
    assert_eq!(
        fix(
            &[r"Symplify\CodingStandard\Fixer\ArrayNotation\StandaloneLineInMultilineArrayFixer",],
            r#"<?php
return [['a'], 'k' => 1, 'm' => 2];
"#,
        ),
        r#"<?php
return [[
    'a'],
    'k' => 1,
    'm' => 2
];
"#
    );
}

/// Symplify stops at the first array without keys
#[test]
fn standalone_stops_at_list() {
    assert_eq!(
        fix(
            &[r"Symplify\CodingStandard\Fixer\ArrayNotation\StandaloneLineInMultilineArrayFixer",],
            r#"<?php
$a = [1, 2];
$b = [
'x' => 1, 'y' => 2];
"#,
        ),
        r#"<?php
$a = [1, 2];
$b = [
'x' => 1, 'y' => 2];
"#
    );
}

/// "method([...])": the line break goes before the "]" of a last array argument
#[test]
fn attribute_array_last() {
    assert_eq!(
        fix(
            &[r"Symplify\CodingStandard\Fixer\Spacing\StandaloneLineSymfonyAttributeParamFixer",],
            r#"<?php
$c = new #[AsCommand(name: 'foo', options: [new InputOption('flag')])] class {};
"#,
        ),
        r#"<?php
$c = new #[AsCommand(
    name: 'foo',
    options: [new InputOption('flag')
])] class {};
"#
    );
}

/// attributes after "new" are skipped, unless they have arguments
#[test]
fn new_attribute_class() {
    assert_eq!(
        fix(
            &[r"PhpCsFixer\Fixer\Operator\NewWithParenthesesFixer",],
            r#"<?php
$a = new #[\AllowDynamicProperties] class {};
$b = new #[Map(target: B::class)] class {};
"#,
        ),
        r#"<?php
$a = new #[\AllowDynamicProperties] class() {};
$b = new #[Map(target: B::class)] class {};
"#
    );
}

/// the operand can be any expression that binds tighter
#[test]
fn shorthand_expression() {
    assert_eq!(
        fix(
            &[r"PhpCsFixer\Fixer\Operator\LongToShorthandOperatorFixer",],
            r#"<?php
$bytes[0] = $bytes[0] ^ $hash[5];
$a = $a . foo($b);
$c = $c + $d * 2;
$e = $e - $f ? 1 : 2;
"#,
        ),
        r#"<?php
$bytes[0] ^= $hash[5];
$a .= foo($b);
$c = $c + $d * 2;
$e = $e - $f ? 1 : 2;
"#
    );
}

/// grouping parentheses are an argument list too
#[test]
fn grouping_parentheses() {
    assert_eq!(
        fix(
            &[r"PhpCsFixer\Fixer\FunctionNotation\MethodArgumentSpaceFixer",],
            r#"<?php
$i ??= (Registry::$a[$c] ??= $r->has('x')
    ? $r
    : null
)->newInstance();
"#,
        ),
        r#"<?php
$i ??= (
    Registry::$a[$c] ??= $r->has('x')
    ? $r
    : null
)->newInstance();
"#
    );
}

/// a line break in an attribute does not make the list multi-line
#[test]
fn attribute_line_break() {
    assert_eq!(
        fix(
            &[r"PhpCsFixer\Fixer\FunctionNotation\MethodArgumentSpaceFixer",],
            r#"<?php
function f(#[A] ?string $id = null, #[B(mapping: [
    'id' => 'id',
])] ?object $post = null) {}
"#,
        ),
        r#"<?php
function f(#[A] ?string $id = null, #[B(mapping: [
    'id' => 'id',
])] ?object $post = null) {}
"#
    );
}

/// the blanks that end a line comment before "?>" are its space
#[test]
fn comment_before_close_tag() {
    assert_eq!(
        fix(
            &[
                r"PhpCsFixer\Fixer\LanguageConstruct\SingleSpaceAroundConstructFixer",
                r"PhpCsFixer\Fixer\Comment\NoTrailingWhitespaceInCommentFixer",
            ],
            r#"<div><?php // note ?></div>
"#,
        ),
        r#"<div><?php // note?></div>
"#
    );
}
