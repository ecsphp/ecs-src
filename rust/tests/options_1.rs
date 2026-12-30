//! Rule options, with the output blink gives for each.

use ecs_rust::fixer::Fixer;
use ecs_rust::json::Value;
use ecs_rust::rules::{
    BinaryOperatorSpaces, BlankLineBeforeStatement, BracesPosition, ClassAttributesSeparation,
    ClassDefinition, ConcatSpace, IncrementStyle, MethodArgumentSpace, NewWithParentheses,
};
use ecs_rust::stream::Stream;

#[track_caller]
fn assert_fixes(rule: &dyn Fixer, options: &str, src: &str, want: &str) {
    let f = rule
        .with_config(&Value::parse(options).unwrap())
        .expect("takes options");
    let mut s = Stream::from_source(src.as_bytes());
    let changed = f.is_candidate(&s) && f.fix(&mut s);
    s.clear_empty_tokens();
    assert_eq!(String::from_utf8(s.render()).unwrap(), want, "{options}");
    assert_eq!(changed, src != want, "{options}");
}

#[test]
fn concat_space_options() {
    let src = r#"<?php
$a = $b.'x' . $c  .  $d;
$e = 1 . 2;
$f = $g. // c
    $h;
"#;
    assert_fixes(
        &ConcatSpace::default(),
        r#"{"spacing": "one"}"#,
        src,
        r#"<?php
$a = $b . 'x' . $c . $d;
$e = 1 . 2;
$f = $g . // c
    $h;
"#,
    );
    assert_fixes(
        &ConcatSpace::default(),
        r#"{"spacing": "none"}"#,
        src,
        r#"<?php
$a = $b.'x'.$c.$d;
$e = 1 . 2;
$f = $g. // c
    $h;
"#,
    );
    assert_fixes(
        &ConcatSpace::default(),
        r#"{}"#,
        src,
        r#"<?php
$a = $b.'x'.$c.$d;
$e = 1 . 2;
$f = $g. // c
    $h;
"#,
    );
}

#[test]
fn increment_style_options() {
    let src = r#"<?php
$i++;
++$j;
for ($a = 0; $a < 3; ++$a) {}
--$this->x[0];
++Foo::$n;
$k = ++$l;
if ($m) --$n;
"#;
    assert_fixes(
        &IncrementStyle::default(),
        r#"{"style": "post"}"#,
        src,
        r#"<?php
$i++;
$j++;
for ($a = 0; $a < 3; $a++) {}
$this->x[0]--;
Foo::$n++;
$k = ++$l;
if ($m) $n--;
"#,
    );
    assert_fixes(
        &IncrementStyle::default(),
        r#"{"style": "pre"}"#,
        src,
        r#"<?php
++$i;
++$j;
for ($a = 0; $a < 3; ++$a) {}
--$this->x[0];
++Foo::$n;
$k = ++$l;
if ($m) --$n;
"#,
    );
}

#[test]
fn new_with_parentheses_options() {
    let src = r#"<?php
$a = new Foo;
$b = new class {};
$c = new class() {};
$d = new $x;
$e = new class () extends Bar {};
"#;
    assert_fixes(
        &NewWithParentheses::default(),
        r#"{"named_class": false}"#,
        src,
        r#"<?php
$a = new Foo;
$b = new class() {};
$c = new class() {};
$d = new $x;
$e = new class () extends Bar {};
"#,
    );
    assert_fixes(
        &NewWithParentheses::default(),
        r#"{"anonymous_class": false}"#,
        src,
        r#"<?php
$a = new Foo();
$b = new class {};
$c = new class {};
$d = new $x();
$e = new class  extends Bar {};
"#,
    );
    assert_fixes(
        &NewWithParentheses::default(),
        r#"{"named_class": false, "anonymous_class": false}"#,
        src,
        r#"<?php
$a = new Foo;
$b = new class {};
$c = new class {};
$d = new $x;
$e = new class  extends Bar {};
"#,
    );
    assert_fixes(
        &NewWithParentheses::default(),
        r#"{}"#,
        src,
        r#"<?php
$a = new Foo();
$b = new class() {};
$c = new class() {};
$d = new $x();
$e = new class () extends Bar {};
"#,
    );
}

#[test]
fn blank_line_before_statement_options() {
    let src = r#"<?php
function f($a) {
    $b = 1;
    if ($a) {
        return 1;
    }
    foreach ($a as $c) {
        $d = 1;
        continue;
    }
    $e = 2;
    /** @var int $g */
    $g = 3;
    yield $g;
    switch ($a) {
        case 1:
            $h = 1;
            break;
        default:
            exit;
    }
    do {
        $i = 1;
    } while ($i);
    $j = 1;
    while ($j) {}
    return $b;
}
"#;
    assert_fixes(
        &BlankLineBeforeStatement::default(),
        r#"{"statements": ["continue", "return"]}"#,
        src,
        r#"<?php
function f($a) {
    $b = 1;
    if ($a) {
        return 1;
    }
    foreach ($a as $c) {
        $d = 1;

        continue;
    }
    $e = 2;
    /** @var int $g */
    $g = 3;
    yield $g;
    switch ($a) {
        case 1:
            $h = 1;
            break;
        default:
            exit;
    }
    do {
        $i = 1;
    } while ($i);
    $j = 1;
    while ($j) {}

    return $b;
}
"#,
    );
    assert_fixes(
        &BlankLineBeforeStatement::default(),
        r#"{"statements": ["if", "foreach", "yield", "phpdoc", "exit", "case", "default", "while"]}"#,
        src,
        r#"<?php
function f($a) {
    $b = 1;

    if ($a) {
        return 1;
    }

    foreach ($a as $c) {
        $d = 1;
        continue;
    }
    $e = 2;

    /** @var int $g */
    $g = 3;

    yield $g;
    switch ($a) {
        case 1:
            $h = 1;
            break;

        default:
            exit;
    }
    do {
        $i = 1;
    } while ($i);
    $j = 1;

    while ($j) {}
    return $b;
}
"#,
    );
    assert_fixes(
        &BlankLineBeforeStatement::default(),
        r#"{"statements": []}"#,
        src,
        r#"<?php
function f($a) {
    $b = 1;
    if ($a) {
        return 1;
    }
    foreach ($a as $c) {
        $d = 1;
        continue;
    }
    $e = 2;
    /** @var int $g */
    $g = 3;
    yield $g;
    switch ($a) {
        case 1:
            $h = 1;
            break;
        default:
            exit;
    }
    do {
        $i = 1;
    } while ($i);
    $j = 1;
    while ($j) {}
    return $b;
}
"#,
    );
}

#[test]
fn class_definition_options() {
    let src = r#"<?php
class A extends B implements
    C,
    D
{
}
class E implements
    F
{
}
interface G extends
    H, I
{
}
$j = new class(
    $k,
    $l
) extends M {
};
$n = new class   ($o) implements
    P,
    Q {
};
"#;
    assert_fixes(
        &ClassDefinition::default(),
        r#"{"single_line": true}"#,
        src,
        r#"<?php
class A extends B implements C, D
{
}
class E implements F
{
}
interface G extends H, I
{
}
$j = new class($k, $l) extends M {
};
$n = new class($o) implements P, Q {
};
"#,
    );
    assert_fixes(
        &ClassDefinition::default(),
        r#"{"single_item_single_line": true}"#,
        src,
        r#"<?php
class A extends B implements
    C,
    D
{
}
class E implements F
{
}
interface G extends
    H, I
{
}
$j = new class($k, $l) extends M {
};
$n = new class($o) implements
    P,
    Q
{
};
"#,
    );
    assert_fixes(
        &ClassDefinition::default(),
        r#"{"multi_line_extends_each_single_line": true}"#,
        src,
        r#"<?php
class A extends B implements
    C,
    D
{
}
class E implements
    F
{
}
interface G extends
    H,
    I
{
}
$j = new class($k, $l) extends M {
};
$n = new class($o) implements
    P,
    Q
{
};
"#,
    );
    assert_fixes(
        &ClassDefinition::default(),
        r#"{"space_before_parenthesis": true, "inline_constructor_arguments": false}"#,
        src,
        r#"<?php
class A extends B implements
    C,
    D
{
}
class E implements
    F
{
}
interface G extends
    H, I
{
}
$j = new class (
    $k,
    $l
) extends M {
};
$n = new class ($o) implements
    P,
    Q
{
};
"#,
    );
    assert_fixes(
        &ClassDefinition::default(),
        r#"{}"#,
        src,
        r#"<?php
class A extends B implements
    C,
    D
{
}
class E implements
    F
{
}
interface G extends
    H, I
{
}
$j = new class($k, $l) extends M {
};
$n = new class($o) implements
    P,
    Q
{
};
"#,
    );
}

#[test]
fn class_attributes_separation_options() {
    let src = r#"<?php
class A
{
    use T1;
    use T2;
    const B = 1;
    const C = 2;
    public $d;
    public $e;
    /** doc */
    public $f;
    public function g() {}
    public function h() {}
}
enum I
{
    case J;
    case K;
}
class L
{
    public function __construct(private int $m) {}

}
"#;
    assert_fixes(
        &ClassAttributesSeparation::default(),
        r#"{"elements": {"const": "one", "method": "one", "property": "one", "trait_import": "none"}}"#,
        src,
        r#"<?php
class A
{
    use T1;
    use T2;

    const B = 1;

    const C = 2;

    public $d;

    public $e;

    /** doc */
    public $f;

    public function g() {}

    public function h() {}
}
enum I
{
    case J;
    case K;
}
class L
{
    public function __construct(private int $m) {}

}
"#,
    );
    assert_fixes(
        &ClassAttributesSeparation::default(),
        r#"{"elements": {"const": "none", "method": "only_if_meta", "property": "none", "trait_import": "one", "case": "none"}}"#,
        src,
        r#"<?php
class A
{
    use T1;

    use T2;

    const B = 1;
    const C = 2;

    public $d;
    public $e;

    /** doc */
    public $f;
    public function g() {}
    public function h() {}
}
enum I
{
    case J;
    case K;
}
class L
{
    public function __construct(private int $m) {}

}
"#,
    );
    assert_fixes(
        &ClassAttributesSeparation::default(),
        r#"{"elements": {"method": "one", "promoted_property": "one"}}"#,
        src,
        r#"<?php
class A
{
    use T1;
    use T2;
    const B = 1;
    const C = 2;
    public $d;
    public $e;
    /** doc */
    public $f;

    public function g() {}

    public function h() {}
}
enum I
{
    case J;
    case K;
}
class L
{
    public function __construct(

private int $m) {}

}
"#,
    );
    assert_fixes(
        &ClassAttributesSeparation::default(),
        r#"{"elements": {"property": "one"}}"#,
        src,
        r#"<?php
class A
{
    use T1;
    use T2;
    const B = 1;
    const C = 2;

    public $d;

    public $e;

    /** doc */
    public $f;
    public function g() {}
    public function h() {}
}
enum I
{
    case J;
    case K;
}
class L
{
    public function __construct(private int $m) {}

}
"#,
    );
}

#[test]
fn braces_position_options() {
    let src = r#"<?php
class A {
    public function b(
        $c
    ) {
        if ($c) {
            $d = function () { return 1; };
        }
        $e = new class {};
        $f = new class { public $g; };
    }
}
function h()
{
    foreach ([] as $i)
    {
    }
}
"#;
    assert_fixes(
        &BracesPosition::default(),
        r#"{"allow_single_line_anonymous_functions": false, "allow_single_line_empty_anonymous_classes": false, "anonymous_classes_opening_brace": "next_line_unless_newline_at_signature_end"}"#,
        src,
        r#"<?php
class A
{
    public function b(
        $c
    ) {
        if ($c) {
            $d = function () {
            return 1;
            };
        }
        $e = new class
        {
        };
        $f = new class
        {
        public $g;
        };
    }
}
function h()
{
    foreach ([] as $i) {
    }
}
"#,
    );
    assert_fixes(
        &BracesPosition::default(),
        r#"{"classes_opening_brace": "same_line", "functions_opening_brace": "same_line"}"#,
        src,
        r#"<?php
class A {
    public function b(
        $c
    ) {
        if ($c) {
            $d = function () { return 1; };
        }
        $e = new class {};
        $f = new class {
        public $g;
        };
    }
}
function h() {
    foreach ([] as $i) {
    }
}
"#,
    );
    assert_fixes(
        &BracesPosition::default(),
        r#"{"control_structures_opening_brace": "next_line_unless_newline_at_signature_end", "anonymous_functions_opening_brace": "next_line_unless_newline_at_signature_end"}"#,
        src,
        r#"<?php
class A
{
    public function b(
        $c
    ) {
        if ($c)
        {
            $d = function ()
            { return 1; };
        }
        $e = new class {};
        $f = new class {
        public $g;
        };
    }
}
function h()
{
    foreach ([] as $i)
    {
    }
}
"#,
    );
    assert_fixes(
        &BracesPosition::default(),
        r#"{}"#,
        src,
        r#"<?php
class A
{
    public function b(
        $c
    ) {
        if ($c) {
            $d = function () { return 1; };
        }
        $e = new class {};
        $f = new class {
        public $g;
        };
    }
}
function h()
{
    foreach ([] as $i) {
    }
}
"#,
    );
}

#[test]
fn method_argument_space_options() {
    let src = r#"<?php
foo($a,$b ,  $c);
bar(
    $d,
    $e, $f
);
baz(
    $g
);
function h(
    #[A]
    $i,
    #[B] $j
) {}
qux(<<<EOT
x
EOT
    , $k);
#[Attr(
    'l',
    'm'
)]
class N {}
#[Attr2(
    'o'
)]
class P {}
"#;
    assert_fixes(
        &MethodArgumentSpace::default(),
        r#"{"on_multiline": "ignore"}"#,
        src,
        r#"<?php
foo($a, $b, $c);
bar(
    $d,
    $e, $f
);
baz(
    $g
);
function h(
    #[A]
    $i,
    #[B] $j
) {}
qux(<<<EOT
x
EOT
    , $k);
#[Attr(
    'l',
    'm'
)]
class N {}
#[Attr2(
    'o'
)]
class P {}
"#,
    );
    assert_fixes(
        &MethodArgumentSpace::default(),
        r#"{"on_multiline": "ensure_single_line", "keep_multiple_spaces_after_comma": true}"#,
        src,
        r#"<?php
foo($a, $b,  $c);
bar($d,    $e, $f);
baz($g);
function h(#[A] $i,    #[B] $j) {}
qux(<<<EOT
x
EOT
    , $k);
#[Attr('l',    'm')]
class N {}
#[Attr2('o')]
class P {}
"#,
    );
    assert_fixes(
        &MethodArgumentSpace::default(),
        r#"{"on_multiline": "ensure_single_line_for_single_argument", "after_heredoc": true, "attribute_placement": "same_line"}"#,
        src,
        r#"<?php
foo($a, $b, $c);
bar(
    $d,
    $e,
    $f
);
baz($g);
function h(
    #[A] $i,
    #[B] $j
) {}
qux(<<<EOT
x
EOT, $k);
#[Attr(
    'l',
    'm'
)]
class N {}
#[Attr2('o')]
class P {}
"#,
    );
    assert_fixes(
        &MethodArgumentSpace::default(),
        r#"{"on_multiline": "ensure_fully_multiline", "attribute_placement": "ignore", "keep_multiple_spaces_after_comma": true}"#,
        src,
        r#"<?php
foo($a, $b,  $c);
bar(
    $d,
    $e,
    $f
);
baz(
    $g
);
function h(
    #[A]
    $i,
    #[B] $j
) {}
qux(<<<EOT
x
EOT
    , $k);
#[Attr(
    'l',
    'm'
)]
class N {}
#[Attr2(
    'o'
)]
class P {}
"#,
    );
    assert_fixes(
        &MethodArgumentSpace::default(),
        r#"{}"#,
        src,
        r#"<?php
foo($a, $b, $c);
bar(
    $d,
    $e,
    $f
);
baz(
    $g
);
function h(
    #[A]
    $i,
    #[B]
    $j
) {}
qux(<<<EOT
x
EOT
    , $k);
#[Attr(
    'l',
    'm'
)]
class N {}
#[Attr2(
    'o'
)]
class P {}
"#,
    );
}

#[test]
fn binary_operator_spaces_options() {
    let src = r#"<?php
$a = 1;
$bb  =  2;
$ccc=3;

$d = [
    'e' => 1,
    'ff'   =>  2,
    'ggg'=>3,
];
$h = $i|$j;
$k = $l / $m+$n;
function o($p = 1, $qq = 2) {
    $r = 1;
    $ss = 2;
}
"#;
    assert_fixes(
        &BinaryOperatorSpaces::default(),
        r#"{"operators": {"=>": "single_space", "=": "single_space"}}"#,
        src,
        r#"<?php
$a = 1;
$bb = 2;
$ccc = 3;

$d = [
    'e' => 1,
    'ff' => 2,
    'ggg' => 3,
];
$h = $i | $j;
$k = $l / $m + $n;
function o($p = 1, $qq = 2) {
    $r = 1;
    $ss = 2;
}
"#,
    );
    assert_fixes(
        &BinaryOperatorSpaces::default(),
        r#"{"operators": {"=>": "align_single_space_minimal", "=": "align"}}"#,
        src,
        r#"<?php
$a   = 1;
$bb  =  2;
$ccc =3;

$d = [
    'e'   => 1,
    'ff'  => 2,
    'ggg' => 3,
];
$h = $i | $j;
$k = $l / $m + $n;
function o($p = 1, $qq = 2) {
    $r  = 1;
    $ss = 2;
}
"#,
    );
    assert_fixes(
        &BinaryOperatorSpaces::default(),
        r#"{"default": "align_single_space_by_scope", "operators": {"|": "no_space", "/": null}}"#,
        src,
        r#"<?php
$a   = 1;
$bb  =  2;
$ccc = 3;

$d   = [
    'e'    => 1,
    'ff'   => 2,
    'ggg'  => 3,
];
$h   = $i|$j;
$k   = $l / $m + $n;
function o($p = 1, $qq = 2) {
    $r  = 1;
    $ss = 2;
}
"#,
    );
    assert_fixes(
        &BinaryOperatorSpaces::default(),
        r#"{"default": null, "operators": {"=": "at_least_single_space", "=>": "align_by_scope"}}"#,
        src,
        r#"<?php
$a = 1;
$bb  =  2;
$ccc = 3;

$d = [
    'e'    => 1,
    'ff'   => 2,
    'ggg'  => 3,
];
$h = $i|$j;
$k = $l / $m+$n;
function o($p = 1, $qq = 2) {
    $r = 1;
    $ss = 2;
}
"#,
    );
    assert_fixes(
        &BinaryOperatorSpaces::default(),
        r#"{"default": "no_space", "operators": {"=>": "align_single_space", "=": "align_single_space_minimal_by_scope"}}"#,
        src,
        r#"<?php
$a   = 1;
$bb  = 2;
$ccc = 3;

$d   = [
    'e'    => 1,
    'ff'   => 2,
    'ggg'  => 3,
];
$h   = $i|$j;
$k   = $l/$m+$n;
function o($p = 1, $qq = 2) {
    $r  = 1;
    $ss = 2;
}
"#,
    );
}
