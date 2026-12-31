//! Cases where ecs-rust differed from PHP ECS, with the output PHP ECS with
//! PHP-CS-Fixer 3.95.33 gives for each. The cases of an if in a body without braces
//! have the output of PHP-CS-Fixer master instead, which fixed them in
//! PHP-CS-Fixer#10033, unreleased.

use ecs_rust::json::Value;
use ecs_rust::rules;
use ecs_rust::stream::Stream;

#[track_caller]
fn assert_fixes(rule: &str, options: &str, src: &str, want: &str) {
    let mut f = rules::all()
        .into_iter()
        .find(|f| f.name() == rule)
        .expect("is a rule");
    if !options.is_empty() {
        f = f
            .with_config(&Value::parse(options).unwrap())
            .expect("takes options");
    }
    for (src, want) in [(src, want), (want, want)] {
        let mut s = Stream::from_source(src.as_bytes());
        let changed = f.is_candidate(&s) && f.fix(&mut s);
        s.clear_empty_tokens();
        assert_eq!(String::from_utf8(s.render()).unwrap(), want, "{src}");
        assert_eq!(changed, src != want, "{src}");
    }
}

#[test]
fn new_with_parentheses_before_pipe() {
    let rule = r"PhpCsFixer\Fixer\Operator\NewWithParenthesesFixer";
    // pipe to first-class callable
    let src = r##"<?php
$a = new X |> foo(...);
"##;
    assert_fixes(rule, "", src, src);
    // pipe chain
    let src = r##"<?php
$a = new X |> foo(...) |> bar(...);
"##;
    assert_fixes(rule, "", src, src);
    // new on the right of a pipe
    assert_fixes(
        rule,
        "",
        r##"<?php
$a = $x |> new X;
"##,
        r##"<?php
$a = $x |> new X();
"##,
    );
    // pipe in array
    assert_fixes(
        rule,
        "",
        r##"<?php
$a = [new X |> foo(...), new Y];
"##,
        r##"<?php
$a = [new X |> foo(...), new Y()];
"##,
    );
    // dynamic class before pipe
    let src = r##"<?php
$a = new $x |> foo(...);
"##;
    assert_fixes(rule, "", src, src);
    // pipe on next line
    let src = r##"<?php
$a = new X
    |> foo(...);
"##;
    assert_fixes(rule, "", src, src);
    // comment before pipe
    let src = r##"<?php
$a = new X /* c */ |> foo(...);
"##;
    assert_fixes(rule, "", src, src);
    // qualified name before pipe
    let src = r##"<?php
$a = new A\B |> foo(...);
"##;
    assert_fixes(rule, "", src, src);
    // static before pipe
    let src = r##"<?php
$a = new static |> foo(...);
"##;
    assert_fixes(rule, "", src, src);
    // no space after pipe
    let src = r##"<?php
$a = new X |>foo(...);
"##;
    assert_fixes(rule, "", src, src);
    // pipe to method callable
    let src = r##"<?php
$a = new X |> $f->g(...);
"##;
    assert_fixes(rule, "", src, src);
    // pipe to static callable
    let src = r##"<?php
$a = new X |> A::b(...);
"##;
    assert_fixes(rule, "", src, src);
    // pipe to parenthesized arrow function
    let src = r##"<?php
$a = new X |> (fn ($x) => $x);
"##;
    assert_fixes(rule, "", src, src);
    // anonymous class before pipe
    assert_fixes(
        rule,
        "",
        r##"<?php
$a = new class {} |> foo(...);
"##,
        r##"<?php
$a = new class() {} |> foo(...);
"##,
    );
    // bitwise or is no pipe
    assert_fixes(
        rule,
        "",
        r##"<?php
$a = new X | $b;
"##,
        r##"<?php
$a = new X() | $b;
"##,
    );
    // pipe, named_class off
    assert_fixes(
        rule,
        r#"{"named_class": false}"#,
        r##"<?php
$a = new X() |> foo(...);
$b = new X () |> foo(...);
$c = $x |> new X();
"##,
        r##"<?php
$a = new X |> foo(...);
$b = new X  |> foo(...);
$c = $x |> new X;
"##,
    );
}

#[test]
fn new_with_parentheses_readonly_anonymous_class() {
    let rule = r"PhpCsFixer\Fixer\Operator\NewWithParenthesesFixer";
    // readonly class
    assert_fixes(
        rule,
        "",
        r##"<?php
$a = new readonly class {};
"##,
        r##"<?php
$a = new readonly class() {};
"##,
    );
    // readonly class, anonymous_class off
    assert_fixes(
        rule,
        r#"{"anonymous_class": false}"#,
        r##"<?php
$a = new readonly class () {};
"##,
        r##"<?php
$a = new readonly class  {};
"##,
    );
}

#[test]
fn new_with_parentheses_anonymous_class_whitespace() {
    let rule = r"PhpCsFixer\Fixer\Operator\NewWithParenthesesFixer";
    // space on both sides
    assert_fixes(
        rule,
        r#"{"anonymous_class": false}"#,
        r##"<?php
$a = new class () {};
"##,
        r##"<?php
$a = new class  {};
"##,
    );
    // space behind
    assert_fixes(
        rule,
        r#"{"anonymous_class": false}"#,
        r##"<?php
$a = new class() {};
"##,
        r##"<?php
$a = new class {};
"##,
    );
    // two spaces on both sides
    assert_fixes(
        rule,
        r#"{"anonymous_class": false}"#,
        r##"<?php
$a = new class  ()  {};
"##,
        r##"<?php
$a = new class    {};
"##,
    );
    // arguments stay
    let src = r##"<?php
$a = new class (1) {};
"##;
    assert_fixes(rule, r#"{"anonymous_class": false}"#, src, src);
    // extends
    assert_fixes(
        rule,
        r#"{"anonymous_class": false}"#,
        r##"<?php
$a = new class () extends A {};
"##,
        r##"<?php
$a = new class  extends A {};
"##,
    );
    // extends and implements
    assert_fixes(
        rule,
        r#"{"anonymous_class": false}"#,
        r##"<?php
$a = new class() extends A implements B {};
"##,
        r##"<?php
$a = new class extends A implements B {};
"##,
    );
    // comment
    assert_fixes(
        rule,
        r#"{"anonymous_class": false}"#,
        r##"<?php
$a = new class /* c */ () {};
"##,
        r##"<?php
$a = new class /* c */  {};
"##,
    );
    // space inside
    assert_fixes(
        rule,
        r#"{"anonymous_class": false}"#,
        r##"<?php
$a = new class ( ) {};
"##,
        r##"<?php
$a = new class   {};
"##,
    );
    // line break before
    assert_fixes(
        rule,
        r#"{"anonymous_class": false}"#,
        r##"<?php
$a = new class
() {};
"##,
        r##"<?php
$a = new class
 {};
"##,
    );
    // line break behind
    assert_fixes(
        rule,
        r#"{"anonymous_class": false}"#,
        r##"<?php
$a = new class ()
{};
"##,
        r##"<?php
$a = new class 
{};
"##,
    );
    // no parentheses
    let src = r##"<?php
$a = new class {};
"##;
    assert_fixes(rule, r#"{"anonymous_class": false}"#, src, src);
    // attribute
    assert_fixes(
        rule,
        r#"{"anonymous_class": false}"#,
        r##"<?php
$a = new #[A] class () {};
"##,
        r##"<?php
$a = new #[A] class  {};
"##,
    );
    // no space
    assert_fixes(
        rule,
        r#"{"anonymous_class": false}"#,
        r##"<?php
$a = new class(){};
"##,
        r##"<?php
$a = new class{};
"##,
    );
    // named class stays
    assert_fixes(
        rule,
        r#"{"anonymous_class": false}"#,
        r##"<?php
$a = new class () {};
$b = new X;
"##,
        r##"<?php
$a = new class  {};
$b = new X();
"##,
    );
}

#[test]
fn class_attributes_separation_closure_in_anonymous_class_arguments() {
    let rule = r"PhpCsFixer\Fixer\ClassNotation\ClassAttributesSeparationFixer";
    // closure argument
    let src = r##"<?php
$a = new class(function () { return 1; }) {
    public $a;
    public $b;
    public function foo() {}
    public function bar() {}
};
"##;
    assert_fixes(rule, "", src, src);
    // static closure argument
    let src = r##"<?php
$a = new class(static function () { return 1; }) {
    public $a;
    public $b;
    public function foo() {}
    public function bar() {}
};
"##;
    assert_fixes(rule, "", src, src);
    // closure in call in arguments
    let src = r##"<?php
$a = new class([1], foo(function () {})) {
    public $a;
    public $b;
    public function foo() {}
    public function bar() {}
};
"##;
    assert_fixes(rule, "", src, src);
    // closure argument and extends
    let src = r##"<?php
$a = new class(function () { $x = 1; }, 2) extends Foo {
    public $a;
    public $b;
    public function foo() {}
    public function bar() {}
};
"##;
    assert_fixes(rule, "", src, src);
    // match argument
    let src = r##"<?php
$a = new class(match($a) { 1 => 2 }) {
    public $a;
    public $b;
    public function foo() {}
    public function bar() {}
};
"##;
    assert_fixes(rule, "", src, src);
    // arrow function argument
    assert_fixes(
        rule,
        "",
        r##"<?php
$a = new class(fn () => 1) {
    public $a;
    public $b;
    public function foo() {}
    public function bar() {}
};
"##,
        r##"<?php
$a = new class(fn () => 1) {
    public $a;

    public $b;

    public function foo() {}

    public function bar() {}
};
"##,
    );
    // plain argument
    assert_fixes(
        rule,
        "",
        r##"<?php
$a = new class(1) {
    public $a;
    public $b;
    public function foo() {}
    public function bar() {}
};
"##,
        r##"<?php
$a = new class(1) {
    public $a;

    public $b;

    public function foo() {}

    public function bar() {}
};
"##,
    );
    // no arguments
    assert_fixes(
        rule,
        "",
        r##"<?php
$a = new class() {
    public $a;
    public $b;
    public function foo() {}
    public function bar() {}
};
"##,
        r##"<?php
$a = new class() {
    public $a;

    public $b;

    public function foo() {}

    public function bar() {}
};
"##,
    );
    // dynamic property argument
    assert_fixes(
        rule,
        "",
        r##"<?php
$a = new class($a->{'b'}, ${'c'}) {
    public $a;
    public $b;
    public function foo() {}
    public function bar() {}
};
"##,
        r##"<?php
$a = new class($a->{'b'}, ${'c'}) {
    public $a;

    public $b;

    public function foo() {}

    public function bar() {}
};
"##,
    );
    // class in arguments
    assert_fixes(
        rule,
        "",
        r##"<?php
$a = new class(new class {
    public $q;
    public $r;
}) {
    public $a;
    public $b;
    public function foo() {}
    public function bar() {}
};
"##,
        r##"<?php
$a = new class(new class {
    public $q;

    public $r;
}) {

    public $a;

    public $b;

    public function foo() {}

    public function bar() {}
};
"##,
    );
    // in a method
    assert_fixes(
        rule,
        "",
        r##"<?php
class A {
    public $x;
    public function foo() {
        return new class(function () { return 1; }) {
            public $a;
            public $b;
        };
    }
    public $y;
    public function bar() {}
}
"##,
        r##"<?php
class A {
    public $x;

    public function foo() {
        return new class(function () { return 1; }) {

            public $a;

            public $b;
        };
    }

    public $y;

    public function bar() {}
}
"##,
    );
    // after a class
    assert_fixes(
        rule,
        "",
        r##"<?php
class A {
    public $x;
    public $y;
}
$a = new class(function () {}) {
    public $a;
    public $b;
    public function foo() {}
    public function bar() {}
};
"##,
        r##"<?php
class A {
    public $x;

    public $y;
}
$a = new class(function () {}) {
    public $a;
    public $b;
    public function foo() {}
    public function bar() {}
};
"##,
    );
    // in a closure argument
    assert_fixes(
        rule,
        "",
        r##"<?php
$a = new class(function () {
    return new class(function () {}) {
        public $q;
        public $r;
    };
}) {
    public $a;
    public $b;
    public function foo() {}
    public function bar() {}
};
"##,
        r##"<?php
$a = new class(function () {
    return new class(function () {}) {

        public $q;

        public $r;
    };
}) {
    public $a;
    public $b;
    public function foo() {}
    public function bar() {}
};
"##,
    );
    // in the body
    assert_fixes(
        rule,
        "",
        r##"<?php
$a = new class(function () {}) {
    public $a;
    public function foo() {
        return new class(function () {}) {
            public $q;
            public $r;
        };
    }
    public function bar() {
        return new class {
            public $s;
            public $t;
        };
    }
};
"##,
        r##"<?php
$a = new class(function () {}) {
    public $a;
    public function foo() {
        return new class(function () {}) {
            public $q;
            public $r;
        };
    }
    public function bar() {
        return new class {
            public $s;

            public $t;
        };
    }
};
"##,
    );
    // in the arguments of a class in a method
    assert_fixes(
        rule,
        "",
        r##"<?php
class A {
    public function foo() {
        return new class(new class(function () {}) {
            public $q;
            public $r;
        }) {
            public $a;
            public $b;
        };
    }
}
"##,
        r##"<?php
class A {
    public function foo() {
        return new class(new class(function () {}) {

            public $q;

            public $r;
        }) {
            public $a;
            public $b;
        };
    }
}
"##,
    );
}

#[test]
fn single_trait_insert_per_statement_in_place() {
    let rule = r"PhpCsFixer\Fixer\ClassNotation\SingleTraitInsertPerStatementFixer";
    // same line
    assert_fixes(
        rule,
        "",
        r##"<?php
class A {
    use A, B;
}
"##,
        r##"<?php
class A {
    use A;use B;
}
"##,
    );
    // three
    assert_fixes(
        rule,
        "",
        r##"<?php
class A {
    use A, B, C;
}
"##,
        r##"<?php
class A {
    use A;use B;use C;
}
"##,
    );
    // next line
    assert_fixes(
        rule,
        "",
        r##"<?php
class A {
    use D,
        E;
}
"##,
        r##"<?php
class A {
    use D;
    use E;
}
"##,
    );
    // adaptations stay
    let src = r##"<?php
class A {
    use F, G { F::a insteadof G; }
}
"##;
    assert_fixes(rule, "", src, src);
    // spaces
    assert_fixes(
        rule,
        "",
        r##"<?php
class A {
        use H ,  I ;
}
"##,
        r##"<?php
class A {
        use H ;use I ;
}
"##,
    );
    // comment
    assert_fixes(
        rule,
        "",
        r##"<?php
class A {
    use J, /* c */ K;
}
"##,
        r##"<?php
class A {
    use J; /* c */use K;
}
"##,
    );
    // single
    let src = r##"<?php
class A {
    use L;
}
"##;
    assert_fixes(rule, "", src, src);
    // one line class
    assert_fixes(
        rule,
        "",
        r##"<?php
class B { use A, B; }
"##,
        r##"<?php
class B { use A;use B; }
"##,
    );
    // no space
    assert_fixes(
        rule,
        "",
        r##"<?php
class C {
	use A,B;
}
"##,
        r##"<?php
class C {
	use A;use B;
}
"##,
    );
    // qualified, mixed
    assert_fixes(
        rule,
        "",
        r##"<?php
class C {
    use \A\B, C\D,
        E;
}
"##,
        r##"<?php
class C {
    use \A\B;use C\D;
    use E;
}
"##,
    );
    // comment before comma
    assert_fixes(
        rule,
        "",
        r##"<?php
class C {
    use F // c
        , G;
}
"##,
        r##"<?php
class C {
    use F // c
        ;use G;
}
"##,
    );
    // blank line
    assert_fixes(
        rule,
        "",
        r##"<?php
class C {
    use H,

        I;
}
"##,
        r##"<?php
class C {
    use H;
    use I;
}
"##,
    );
    // docblock before
    assert_fixes(
        rule,
        "",
        r##"<?php
class C {
    /** d */ use J, K;
}
"##,
        r##"<?php
class C {
    /** d */ use J;use K;
}
"##,
    );
    // less indent on next line
    assert_fixes(
        rule,
        "",
        r##"<?php
class C {
    use L,
 M;
}
"##,
        r##"<?php
class C {
    use L;
    use M;
}
"##,
    );
    // trait and enum
    assert_fixes(
        rule,
        "",
        r##"<?php
trait T { use A, B; }
enum E { use A,  B; }
"##,
        r##"<?php
trait T { use A;use B; }
enum E { use A;use B; }
"##,
    );
    // closure use stays
    let src = r##"<?php
$f = function () use ($a, $b) {};
"##;
    assert_fixes(rule, "", src, src);
    // CRLF
    assert_fixes(
        rule,
        "",
        "<?php\r\nclass C {\r\n    use A,\r\n        B;\r\n    use C, D;\r\n}\r\n",
        "<?php\r\nclass C {\r\n    use A;\r\n    use B;\r\n    use C;use D;\r\n}\r\n",
    );
    // anonymous class
    assert_fixes(
        rule,
        "",
        r##"<?php
$a = new class {
    use A, B;
};
"##,
        r##"<?php
$a = new class {
    use A;use B;
};
"##,
    );
}

#[test]
fn lower_case_keyword_constant_and_case_names() {
    let rule = r"PHP_CodeSniffer\Standards\Generic\Sniffs\PHP\LowerCaseKeywordSniff";
    // typed constant
    let src = r##"<?php
final class ReactEvent
{
    public const string EXIT = 'exit';
    const int DIE = 3;
    public const ?string EVAL = null;
    public const string DATA = self::EXIT;
}
"##;
    assert_fixes(rule, "", src, src);
    // untyped constant
    let src = r##"<?php
class A
{
    const EXIT = 1;
    public const DIE = 2;
}
"##;
    assert_fixes(rule, "", src, src);
    // enum case
    let src = r##"<?php
enum E { case EXIT; case DIE; const X = self::EXIT; }
"##;
    assert_fixes(rule, "", src, src);
    // backed enum case
    let src = r##"<?php
enum E: int { case EXIT = 1; case DIE = 2; case Parent = 3; case SELF = 4; }
"##;
    assert_fixes(rule, "", src, src);
    // keywords
    assert_fixes(
        rule,
        "",
        r##"<?php
class A extends B { function f() { $c = EXIT; EVAL("1"); DIE(1); new PARENT; SELF::f(); EXIT; } }
"##,
        r##"<?php
class A extends B { function f() { $c = exit; eval("1"); die(1); new parent; self::f(); exit; } }
"##,
    );
}

#[test]
fn no_superfluous_elseif_in_unbraced_body() {
    let rule = r"PhpCsFixer\Fixer\ControlStructure\NoSuperfluousElseifFixer";
    // if in if
    let src = r##"<?php
function f($q, $a, $b) {
    if ($q) if ($a) {return;} elseif ($b) { foo(); }
}
"##;
    assert_fixes(rule, "", src, src);
    // if in elseif
    let src = r##"<?php
function f($q, $a, $b) {
    if ($q) {} elseif ($q) if ($a) {return;} elseif ($b) { foo(); }
}
"##;
    assert_fixes(rule, "", src, src);
    // if in else if
    let src = r##"<?php
function f($q, $a, $b) {
    if ($q) {} else if ($q) if ($a) {return;} elseif ($b) { foo(); }
}
"##;
    assert_fixes(rule, "", src, src);
    // if in while
    let src = r##"<?php
function f($q, $a, $b) {
    while ($q) if ($a) {return;} elseif ($b) { foo(); }
}
"##;
    assert_fixes(rule, "", src, src);
    // if in for
    let src = r##"<?php
function f($q, $a, $b) {
    for (;;) if ($a) {return;} elseif ($b) { foo(); }
}
"##;
    assert_fixes(rule, "", src, src);
    // if in foreach
    let src = r##"<?php
function f($q, $a, $b) {
    foreach ($q as $z) if ($a) {return;} elseif ($b) { foo(); }
}
"##;
    assert_fixes(rule, "", src, src);
    // if in do
    let src = r##"<?php
function f($q, $a, $b) {
    do if ($a) {return;} elseif ($b) { foo(); } while ($q);
}
"##;
    assert_fixes(rule, "", src, src);
    // if in declare
    let src = r##"<?php
function f($q, $a, $b) {
    declare(ticks=1) if ($a) {return;} elseif ($b) { foo(); }
}
"##;
    assert_fixes(rule, "", src, src);
    // else if, in if
    let src = r##"<?php
function f($q, $a, $b) {
    if ($q) if ($a) {return;} else if ($b) { foo(); }
}
"##;
    assert_fixes(rule, "", src, src);
    // no braces, in if
    let src = r##"<?php
function f($q, $a, $b) {
    if ($q) if ($a) return; elseif ($b) foo();
}
"##;
    assert_fixes(rule, "", src, src);
    // chain in if
    let src = r##"<?php
function f($q, $a, $b) {
    if ($q) if ($a) {return;} elseif ($b) { return; } elseif ($q) { foo(); } else { bar(); }
}
"##;
    assert_fixes(rule, "", src, src);
    // comment before the inner if
    let src = r##"<?php
function f($q, $a, $b) {
    if ($q) /* c */ if ($a) {return;} elseif ($b) { foo(); }
}
"##;
    assert_fixes(rule, "", src, src);
    // inner if on next line
    let src = r##"<?php

                if ($a)
                    if ($b) {
                        return 1;
                    } elseif ($c) {
                        echo 2;
                    }"##;
    assert_fixes(rule, "", src, src);
    // else if of the outer if
    let src = r##"<?php
function f($q, $a, $b) {
    if ($q) {} else if ($a) {return;} elseif ($b) { foo(); }
}
"##;
    assert_fixes(rule, "", src, src);
    // braced if
    assert_fixes(
        rule,
        "",
        r##"<?php
function f($q, $a, $b) {
    if ($q) { if ($a) {return;} elseif ($b) { foo(); } }
}
"##,
        r##"<?php
function f($q, $a, $b) {
    if ($q) { if ($a) {return;}
    if ($b) { foo(); } }
}
"##,
    );
    // braced while
    assert_fixes(
        rule,
        "",
        r##"<?php
function f($q, $a, $b) {
    while ($q) { if ($a) {return;} elseif ($b) { foo(); } }
}
"##,
        r##"<?php
function f($q, $a, $b) {
    while ($q) { if ($a) {return;}
    if ($b) { foo(); } }
}
"##,
    );
    // braced do
    assert_fixes(
        rule,
        "",
        r##"<?php
function f($q, $a, $b) {
    do { if ($a) {return;} elseif ($b) { foo(); } } while ($q);
}
"##,
        r##"<?php
function f($q, $a, $b) {
    do { if ($a) {return;}
    if ($b) { foo(); } } while ($q);
}
"##,
    );
    // alternative syntax if
    assert_fixes(
        rule,
        "",
        r##"<?php
function f($q, $a, $b) {
    if ($q): if ($a) {return;} elseif ($b) { foo(); } endif;
}
"##,
        r##"<?php
function f($q, $a, $b) {
    if ($q): if ($a) {return;}
    if ($b) { foo(); } endif;
}
"##,
    );
    // alternative syntax else
    assert_fixes(
        rule,
        "",
        r##"<?php
function f($q, $a, $b) {
    if ($q): foo(); else: if ($a) {return;} elseif ($b) { foo(); } endif;
}
"##,
        r##"<?php
function f($q, $a, $b) {
    if ($q): foo(); else: if ($a) {return;}
    if ($b) { foo(); } endif;
}
"##,
    );
    // alternative syntax while
    assert_fixes(
        rule,
        "",
        r##"<?php
function f($q, $a, $b) {
    while ($q): if ($a) {return;} elseif ($b) { foo(); } endwhile;
}
"##,
        r##"<?php
function f($q, $a, $b) {
    while ($q): if ($a) {return;}
    if ($b) { foo(); } endwhile;
}
"##,
    );
    // switch case with parentheses
    assert_fixes(
        rule,
        "",
        r##"<?php
function f($q, $a, $b) {
    switch ($q) { case (1): if ($a) {return;} elseif ($b) { foo(); } }
}
"##,
        r##"<?php
function f($q, $a, $b) {
    switch ($q) { case (1): if ($a) {return;}
    if ($b) { foo(); } }
}
"##,
    );
    // after a call
    assert_fixes(
        rule,
        "",
        r##"<?php
function f($q, $a, $b) {
    foo($q); if ($a) {return;} elseif ($b) { foo(); }
}
"##,
        r##"<?php
function f($q, $a, $b) {
    foo($q); if ($a) {return;}
    if ($b) { foo(); }
}
"##,
    );
    // after a close tag
    assert_fixes(
        rule,
        "",
        r##"<?php
function f($a, $b) {
    foo($a) ?>
<?php if ($a) {return;} elseif ($b) { foo(); }
}
"##,
        r##"<?php
function f($a, $b) {
    foo($a) ?>
<?php if ($a) {return;}
    if ($b) { foo(); }
}
"##,
    );
    // line break of the open tag only
    assert_fixes(
        rule,
        "",
        r##"<?php
if ($b) return 1; elseif ($c) return 2;
"##,
        r##"<?php
if ($b) return 1; if ($c) return 2;
"##,
    );
    // blank line behind the open tag
    assert_fixes(
        rule,
        "",
        r##"<?php

if ($b) return 1; elseif ($c) return 2;
"##,
        r##"<?php

if ($b) return 1;
if ($c) return 2;
"##,
    );
    // CRLF behind the open tag
    assert_fixes(
        rule,
        "",
        "<?php\r\nif ($b) return 1; elseif ($c) return 2;\r\n",
        "<?php\r\nif ($b) return 1; if ($c) return 2;\r\n",
    );
}

#[test]
fn no_useless_else_in_unbraced_body() {
    let rule = r"PhpCsFixer\Fixer\ControlStructure\NoUselessElseFixer";
    // if in if
    let src = r##"<?php
if ($a) if ($b) return 1; else return 2;
"##;
    assert_fixes(rule, "", src, src);
    // if in if, braces
    let src = r##"<?php
function f($q, $a, $b) {
    if ($q) if ($a) { return 1; } else { foo(); }
}
"##;
    assert_fixes(rule, "", src, src);
    // if in elseif
    let src = r##"<?php
function f($q, $a, $b) {
    if ($q) {} elseif ($q) if ($a) { return 1; } else { foo(); }
}
"##;
    assert_fixes(rule, "", src, src);
    // if in while
    let src = r##"<?php
function f($q, $a, $b) {
    while ($q) if ($a) { return 1; } else { foo(); }
}
"##;
    assert_fixes(rule, "", src, src);
    // if in for
    let src = r##"<?php
function f($q, $a, $b) {
    for (;;) if ($a) { return 1; } else { foo(); }
}
"##;
    assert_fixes(rule, "", src, src);
    // if in foreach
    let src = r##"<?php
function f($q, $a, $b) {
    foreach ($q as $z) if ($a) return 1; else foo();
}
"##;
    assert_fixes(rule, "", src, src);
    // if in do
    let src = r##"<?php
function f($q, $a, $b) {
    do if ($a) { return 1; } else { foo(); } while ($q);
}
"##;
    assert_fixes(rule, "", src, src);
    // if in declare
    let src = r##"<?php
function f($q, $a, $b) {
    declare(ticks=1) if ($a) { return 1; } else { foo(); }
}
"##;
    assert_fixes(rule, "", src, src);
    // nested if without braces
    let src = r##"<?php
                    if ($x)
                        if ($y) {
                            return 1;
                        } else {
                            return 2;
                        }

                    return 3;
                "##;
    assert_fixes(rule, "", src, src);
    // if without braces in do-while
    let src = r##"<?php
                    do
                        if ($y) {
                            return 1;
                        } else {
                            ++$x;
                        }
                    while ($x < 3);
                "##;
    assert_fixes(rule, "", src, src);
    // braced if
    assert_fixes(
        rule,
        "",
        r##"<?php
function f($q, $a, $b) {
    if ($q) { if ($a) { return 1; } else { foo(); } }
}
"##,
        r##"<?php
function f($q, $a, $b) {
    if ($q) { if ($a) { return 1; }   foo();  }
}
"##,
    );
    // braced while
    assert_fixes(
        rule,
        "",
        r##"<?php
function f($q, $a, $b) {
    while ($q) { if ($a) { break; } else { foo(); } }
}
"##,
        r##"<?php
function f($q, $a, $b) {
    while ($q) { if ($a) { break; }   foo();  }
}
"##,
    );
    // alternative syntax if
    assert_fixes(
        rule,
        "",
        r##"<?php
function f($q, $a, $b) {
    if ($q): if ($a) { return 1; } else { foo(); } endif;
}
"##,
        r##"<?php
function f($q, $a, $b) {
    if ($q): if ($a) { return 1; }   foo();  endif;
}
"##,
    );
    // alternative syntax else
    assert_fixes(
        rule,
        "",
        r##"<?php
function f($q, $a, $b) {
    if ($q): foo(); else: if ($a) { return 1; } else { foo(); } endif;
}
"##,
        r##"<?php
function f($q, $a, $b) {
    if ($q): foo(); else: if ($a) { return 1; }   foo();  endif;
}
"##,
    );
    // switch case with parentheses
    assert_fixes(
        rule,
        "",
        r##"<?php
function f($q, $a, $b) {
    switch ($q) { case (1): if ($a) { return 1; } else { foo(); } }
}
"##,
        r##"<?php
function f($q, $a, $b) {
    switch ($q) { case (1): if ($a) { return 1; }   foo();  }
}
"##,
    );
    // after a call
    assert_fixes(
        rule,
        "",
        r##"<?php
function f($q, $a, $b) {
    foo($q); if ($a) { return 1; } else { foo(); }
}
"##,
        r##"<?php
function f($q, $a, $b) {
    foo($q); if ($a) { return 1; }   foo(); 
}
"##,
    );
    // after a close tag
    assert_fixes(
        rule,
        "",
        r##"<?php
function f($a) {
    foo($a) ?>
<?php if ($a) { return 1; } else { foo(); }
}
"##,
        r##"<?php
function f($a) {
    foo($a) ?>
<?php if ($a) { return 1; }   foo(); 
}
"##,
    );
}

#[test]
fn simplified_if_return_in_unbraced_body() {
    let rule = r"PhpCsFixer\Fixer\ControlStructure\SimplifiedIfReturnFixer";
    // elseif in no braces loop
    let src = r##"<?php foreach ($foo as $bar) if ($bar) { return $bar; } elseif ($baz) { return true; } return false;"##;
    assert_fixes(rule, "", src, src);
    // elseif in no braces if
    let src = r##"<?php if ($foo) if ($bar) { return $bar; } elseif ($baz) { return true; } return false;"##;
    assert_fixes(rule, "", src, src);
    // elseif in braced loop
    assert_fixes(
        rule,
        "",
        r##"<?php foreach ($foo as $bar) { if ($bar) { return 1; } elseif ($baz) { return true; } return false; }"##,
        r##"<?php foreach ($foo as $bar) { if ($bar) { return 1; } return (bool) ($baz); }"##,
    );
    // elseif
    assert_fixes(
        rule,
        "",
        r##"<?php if ($bar) { return 1; } elseif ($baz) { return true; } return false;"##,
        r##"<?php if ($bar) { return 1; } return (bool) ($baz);"##,
    );
}

#[test]
fn attribute_and_target_spacing_comment_between() {
    let rule = r"SlevomatCodingStandard\Sniffs\Attributes\AttributeAndTargetSpacingSniff";
    // line comment
    assert_fixes(
        rule,
        "",
        r##"<?php
class A {
    #[A]
    // c
    public function a() {}
}
"##,
        r##"<?php
class A {
    #[A]
    public function a() {}
}
"##,
    );
    // hash comment
    assert_fixes(
        rule,
        "",
        r##"<?php
class A {
    #[A]
    # c
    public function a() {}
}
"##,
        r##"<?php
class A {
    #[A]
    public function a() {}
}
"##,
    );
    // block comment
    assert_fixes(
        rule,
        "",
        r##"<?php
class A {
    #[A]
    /* c */
    public function a() {}
}
"##,
        r##"<?php
class A {
    #[A]
    public function a() {}
}
"##,
    );
    // comment on the line of the attribute
    let src = r##"<?php
class A {
    #[A] // c
    public function a() {}
}
"##;
    assert_fixes(rule, "", src, src);
    // two comments
    assert_fixes(
        rule,
        "",
        r##"<?php
class A {
    #[A]
    // c
    // d
    public function a() {}
}
"##,
        r##"<?php
class A {
    #[A]
    public function a() {}
}
"##,
    );
    // blank lines around
    assert_fixes(
        rule,
        "",
        r##"<?php
class A {
    #[A]

    // c

    public function a() {}
}
"##,
        r##"<?php
class A {
    #[A]
    public function a() {}
}
"##,
    );
    // doc comment
    let src = r##"<?php
class A {
    #[A]
    /** doc */
    public function a() {}
}
"##;
    assert_fixes(rule, "", src, src);
    // doc comment and comment
    let src = r##"<?php
class A {
    #[A]
    /** doc */
    // c
    public function a() {}
}
"##;
    assert_fixes(rule, "", src, src);
    // all on one line
    assert_fixes(
        rule,
        "",
        r##"<?php
class A {
    #[A] /* c */ public function a() {}
}
"##,
        r##"<?php
class A {
    #[A]/* c */ 
	public function a() {}
}
"##,
    );
    // comment on the line of the target
    let src = r##"<?php
class A {
    #[A]
    /* c */ public function a() {}
}
"##;
    assert_fixes(rule, "", src, src);
    // comment before that on the line of the target
    assert_fixes(
        rule,
        "",
        r##"<?php
class A {
    #[A]
    // c
    /* d */ public function a() {}
}
"##,
        r##"<?php
class A {
    #[A]
    /* d */ public function a() {}
}
"##,
    );
    // block comment on the line of the attribute
    let src = r##"<?php
class A {
    #[A] /* c */
    public function a() {}
}
"##;
    assert_fixes(rule, "", src, src);
    // comment of two lines
    assert_fixes(
        rule,
        "",
        r##"<?php
class A {
    #[A]
    /* c
       d */
    public function a() {}
}
"##,
        r##"<?php
class A {
    #[A]
    public function a() {}
}
"##,
    );
    // comment on the line of the attribute and the next
    assert_fixes(
        rule,
        "",
        r##"<?php
class A {
    #[A] // c
    // d
    public function a() {}
}
"##,
        r##"<?php
class A {
    #[A]
    public function a() {}
}
"##,
    );
    // two attributes
    assert_fixes(
        rule,
        "",
        r##"<?php
class A {
    #[A]
    #[B]
    // c
    public function a() {}
}
"##,
        r##"<?php
class A {
    #[A]
    #[B]
    public function a() {}
}
"##,
    );
    // two comments on one line
    assert_fixes(
        rule,
        "",
        r##"<?php
class A {
    #[A]  /* c */  /* d */  public function a() {}
}
"##,
        r##"<?php
class A {
    #[A]/* c */  /* d */  
	public function a() {}
}
"##,
    );
    // no indent
    assert_fixes(
        rule,
        "",
        r##"<?php
#[A]
// c
function a() {}

#[B] // c

function b() {}

#[C]


/* c */

class C {}
"##,
        r##"<?php
#[A]
function a() {}

#[B]
function b() {}

#[C]
class C {}
"##,
    );
    // tabs
    assert_fixes(
        rule,
        "",
        r##"<?php
class A {
	#[A]
	// c
	public function a() {}
}
"##,
        r##"<?php
class A {
	#[A]
	public function a() {}
}
"##,
    );
    // CRLF
    assert_fixes(
        rule,
        "",
        "<?php\r\nclass A {\r\n    #[A]\r\n    // c\r\n    public function a() {}\r\n}\r\n",
        "<?php\r\nclass A {\r\n    #[A]\r\n    public function a() {}\r\n}\r\n",
    );
    // linesCount 1
    let src = r##"<?php
class A {
    #[A]
    // c
    public function a() {}
}
"##;
    assert_fixes(rule, r#"{"linesCount": 1}"#, src, src);
    // linesCount 1, comment and blank line
    assert_fixes(
        rule,
        r#"{"linesCount": 1}"#,
        r##"<?php
class A {
    #[A]
    // c

    public function a() {}
}
"##,
        r##"<?php
class A {
    #[A]

    public function a() {}
}
"##,
    );
    // linesCount 1, comment on the line of the attribute
    assert_fixes(
        rule,
        r#"{"linesCount": 1}"#,
        r##"<?php
class A {
    #[A] // c
    public function a() {}
}
"##,
        r##"<?php
class A {
    #[A]

    public function a() {}
}
"##,
    );
    // linesCount 1, right
    let src = r##"<?php
class A {
    #[A]

    public function a() {}
}
"##;
    assert_fixes(rule, r#"{"linesCount": 1}"#, src, src);
    // linesCount 1, comment as the blank line
    let src = r##"<?php
class A {
    #[A]
    // c
    public function a() {}

    #[B]
    /* c */
    public function b() {}
}
"##;
    assert_fixes(rule, r#"{"linesCount": 1}"#, src, src);
    // linesCount 2
    let src = r##"<?php
class A {
    #[A]
    // c
    // d
    public function a() {}
}
"##;
    assert_fixes(rule, r#"{"linesCount": 2}"#, src, src);
    // linesCount 2, one comment
    assert_fixes(
        rule,
        r#"{"linesCount": 2}"#,
        r##"<?php
class A {
    #[A]
    // c
    public function a() {}
}
"##,
        r##"<?php
class A {
    #[A]


    public function a() {}
}
"##,
    );
    // allowOnSameLine
    assert_fixes(
        rule,
        r#"{"allowOnSameLine": true}"#,
        r##"<?php
class A {
    #[A] /* c */ public function a() {}

    #[B]
    // c
    public function b() {}
}
"##,
        r##"<?php
class A {
    #[A] /* c */ public function a() {}

    #[B]
    public function b() {}
}
"##,
    );
}

#[test]
fn return_type_declaration_like_php() {
    let rule = r"PhpCsFixer\Fixer\FunctionNotation\ReturnTypeDeclarationFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php
enum Foo : string {}
"##,
        r##"<?php
enum Foo: string {}
"##,
    );
    assert_fixes(
        rule,
        "",
        r##"<?php
$a = function () use ($b)  :  int { return 1; };
"##,
        r##"<?php
$a = function () use ($b): int { return 1; };
"##,
    );
}

#[test]
fn no_whitespace_before_comma_in_array_like_php() {
    let rule = r"PhpCsFixer\Fixer\ArrayNotation\NoWhitespaceBeforeCommaInArrayFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php
$a = array(1 , [2 , 3], foo(4 , 5));
"##,
        r##"<?php
$a = array(1, [2, 3], foo(4 , 5));
"##,
    );
}

#[test]
fn blank_line_between_import_groups_like_php() {
    let rule = r"PhpCsFixer\Fixer\Whitespace\BlankLineBetweenImportGroupsFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php
use A;
use function b;
use B\{C, D};
use const E;
"##,
        r##"<?php
use A;

use function b;

use B\{C, D};

use const E;
"##,
    );
    assert_fixes(
        rule,
        "",
        r##"<?php
namespace A {
    use B;
    use const C;
}
namespace D {
    use E;
    use function f;
}
"##,
        r##"<?php
namespace A {
    use B;

    use const C;
}
namespace D {
    use E;

    use function f;
}
"##,
    );
    assert_fixes(
        rule,
        "",
        r##"<?php
use A;
/* b */
use function c;
"##,
        r##"<?php
use A;

/* b */
use function c;
"##,
    );
}

#[test]
fn control_structure_continuation_position_like_php() {
    let rule = r"PhpCsFixer\Fixer\ControlStructure\ControlStructureContinuationPositionFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php
do {
    a();
}while ($b);
try {
    a();
}
finally {
    b();
}
"##,
        r##"<?php
do {
    a();
} while ($b);
try {
    a();
} finally {
    b();
}
"##,
    );
}

#[test]
fn lowercase_keywords_like_php() {
    let rule = r"PhpCsFixer\Fixer\Casing\LowercaseKeywordsFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php
EVAL('');
$a = Foo::CLASS;
if ($a) {
    EXIT(1);
}
"##,
        r##"<?php
eval('');
$a = Foo::class;
if ($a) {
    exit(1);
}
"##,
    );
    assert_fixes(
        rule,
        "",
        r##"<?php
$a->EXIT();
"##,
        r##"<?php
$a->EXIT();
"##,
    );
}

#[test]
fn ordered_imports_like_php() {
    let rule = r"PhpCsFixer\Fixer\Import\OrderedImportsFixer";
    assert_fixes(
        rule,
        r#"{"sort_algorithm":"alpha","imports_order":["class","function","const"]}"#,
        r##"<?php
use const A\B;
use D\{F, E};
use function A\{d, c};
use C;
"##,
        r##"<?php
use C;
use D\{E, F};
use function A\{c, d};
use const A\B;
"##,
    );
    assert_fixes(
        rule,
        r#"{"sort_algorithm":"alpha","imports_order":["class","function","const"]}"#,
        r##"<?php
use B;
// c
use A;
"##,
        r##"<?php
use A;
// c
use B;
"##,
    );
}

#[test]
fn single_line_after_imports_like_php() {
    let rule = r"PhpCsFixer\Fixer\Import\SingleLineAfterImportsFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php use A\B;"##,
        r##"<?php use A\B;

"##,
    );
    assert_fixes(
        rule,
        "",
        r##"<?php
use A\{B, C};
$a = new class(function () use ($b): void {}) {
    use D;
    public $e;
};
"##,
        r##"<?php
use A\{B, C};

$a = new class(function () use ($b): void {}) {
    use D;
    public $e;
};
"##,
    );
    assert_fixes(
        rule,
        "",
        r##"<?php
namespace A {
    use B;
    class C {}
}
"##,
        r##"<?php
namespace A {
    use B;

    class C {}
}
"##,
    );
}

#[test]
fn whitespace_after_comma_in_array_like_php() {
    let rule = r"PhpCsFixer\Fixer\ArrayNotation\WhitespaceAfterCommaInArrayFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php
$a = array(1,[2,3], foo(4,5));
"##,
        r##"<?php
$a = array(1, [2, 3], foo(4,5));
"##,
    );
}

#[test]
fn array_syntax_like_php() {
    let rule = r"PhpCsFixer\Fixer\ArrayNotation\ArraySyntaxFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php
$a = array (1, 2);
"##,
        r##"<?php
$a =  [1, 2];
"##,
    );
}

#[test]
fn trailing_comma_in_multiline_like_php() {
    let rule = r"PhpCsFixer\Fixer\ControlStructure\TrailingCommaInMultilineFixer";
    assert_fixes(
        rule,
        r#"{"elements":["arguments","arrays"]}"#,
        r##"<?php
eval(
    $a
);
exit(
    $a
);
foo(
    $a
);
"##,
        r##"<?php
eval(
    $a
);
exit(
    $a
);
foo(
    $a,
);
"##,
    );
}

#[test]
fn statement_indentation_like_php() {
    let rule = r"PhpCsFixer\Fixer\Whitespace\StatementIndentationFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php
class A
{
    use B,
    C;
}
"##,
        r##"<?php
class A
{
    use B,
        C;
}
"##,
    );
    assert_fixes(
        rule,
        "",
        r##"<?php if ($a) { ?>
    <ul>
        <?php if ($b) { ?>
            b
        <?php }
        if ($c) { ?>
            c
        <?php } ?>
    </ul>
<?php } ?>
"##,
        r##"<?php if ($a) { ?>
    <ul>
        <?php if ($b) { ?>
            b
        <?php }
        if ($c) { ?>
            c
        <?php } ?>
    </ul>
<?php } ?>
"##,
    );
    assert_fixes(
        rule,
        "",
        r##"<?php
use A\{
    B,
    function c,
    const D
};
"##,
        r##"<?php
use A\{
    B,
    function c,
    const D
};
"##,
    );
}

#[test]
fn method_argument_space_like_php() {
    let rule = r"PhpCsFixer\Fixer\FunctionNotation\MethodArgumentSpaceFixer";
    assert_fixes(
        rule,
        r#"{"on_multiline":"ensure_fully_multiline"}"#,
        r##"<?php
    foo($a,
        $b);
"##,
        r##"<?php
    foo(
    $a,
    $b
);
"##,
    );
}

#[test]
fn function_declaration_like_php() {
    let rule = r"PhpCsFixer\Fixer\FunctionNotation\FunctionDeclarationFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php
function
foo ($a){}
$b = function()use($a){};
$c = static  fn ($a) => 1;
"##,
        r##"<?php
function foo($a) {}
$b = function () use ($a) {};
$c = static fn ($a) => 1;
"##,
    );
}

#[test]
fn no_singleline_whitespace_before_semicolons_like_php() {
    let rule = r"PhpCsFixer\Fixer\Semicolon\NoSinglelineWhitespaceBeforeSemicolonsFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php ;
$a = 1 ;
"##,
        r##"<?php ;
$a = 1;
"##,
    );
}

#[test]
fn no_closing_tag_like_php() {
    let rule = r"PhpCsFixer\Fixer\PhpTag\NoClosingTagFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php
use A\{B, C} ?>
"##,
        r##"<?php
use A\{B, C};"##,
    );
    assert_fixes(
        rule,
        "",
        r##"<?php
foo(); // a ?>
"##,
        r##"<?php
foo(); // a"##,
    );
}

#[test]
fn single_class_element_per_statement_like_php() {
    let rule = r"PhpCsFixer\Fixer\ClassNotation\SingleClassElementPerStatementFixer";
    assert_fixes(
        rule,
        r#"{"elements":["property"]}"#,
        r##"<?php
class A { public $b, $c;

    public $d, $e;
}
"##,
        r##"<?php
class A { public $b; public $c;

    public $d;
    public $e;
}
"##,
    );
}

#[test]
fn lowercase_static_reference_like_php() {
    let rule = r"PhpCsFixer\Fixer\Casing\LowercaseStaticReferenceFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php
namespace A\Parent;

class B
{
    function c(): SELF
    {
        return new STATIC;
    }
}
"##,
        r##"<?php
namespace A\Parent;

class B
{
    function c(): self
    {
        return new static;
    }
}
"##,
    );
}

#[test]
fn types_spaces_like_php() {
    let rule = r"PhpCsFixer\Fixer\Whitespace\TypesSpacesFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php
function a(A | B ...$c): A | B {}
$d = function () use ($a): A & B {};
"##,
        r##"<?php
function a(A|B ...$c): A|B {}
$d = function () use ($a): A&B {};
"##,
    );
}

#[test]
fn ordered_types_like_php() {
    let rule = r"PhpCsFixer\Fixer\ClassNotation\OrderedTypesFixer";
    assert_fixes(
        rule,
        r#"{"null_adjustment":"always_last","sort_algorithm":"none"}"#,
        r##"<?php
function a(null|string &$b, null|int ...$c) {}
class D { static null|int $e; }
"##,
        r##"<?php
function a(string|null &$b, int|null ...$c) {}
class D { static int|null $e; }
"##,
    );
}

#[test]
fn line_ending_like_php() {
    let rule = r"PhpCsFixer\Fixer\Whitespace\LineEndingFixer";
    assert_fixes(
        rule,
        "",
        "<?php\r\n$a = 1;\r\n?>\r\nb\r\n",
        "<?php\n$a = 1;\n?>\nb\r\n",
    );
}

#[test]
fn indentation_type_like_php() {
    let rule = r"PhpCsFixer\Fixer\Whitespace\IndentationTypeFixer";
    assert_fixes(
        rule,
        "",
        "<?php\nif ($a) {\n  \tb();\n      c();\n}\n",
        r##"<?php
if ($a) {
    b();
      c();
}
"##,
    );
}

#[test]
fn unary_operator_spaces_like_php() {
    let rule = r"PhpCsFixer\Fixer\Operator\UnaryOperatorSpacesFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php
$a = strlen( ... );
function b(): A & B {}
$c = ! $a;
"##,
        r##"<?php
$a = strlen( ... );
function b(): A & B {}
$c = !$a;
"##,
    );
}

#[test]
fn spaces_inside_parentheses_like_php() {
    let rule = r"PhpCsFixer\Fixer\Whitespace\SpacesInsideParenthesesFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php
$a = ( string ) foo( $b );
"##,
        r##"<?php
$a = ( string ) foo($b);
"##,
    );
}

#[test]
fn new_with_parentheses_like_php() {
    let rule = r"PhpCsFixer\Fixer\Operator\NewWithParenthesesFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php
$a = new class /* b */ ($c) extends D {};
$e = new F /* g */ ($c);
"##,
        r##"<?php
$a = new class /* b */ ($c) extends D {};
$e = new F /* g */ ($c);
"##,
    );
}

#[test]
fn elseif_like_php() {
    let rule = r"PhpCsFixer\Fixer\ControlStructure\ElseifFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php
if ($a) {
} else
if ($b) {
} else /* c */ if ($d) {
}
"##,
        r##"<?php
if ($a) {
} elseif ($b) {
} elseif/* c */ ($d) {
}
"##,
    );
}

#[test]
fn switch_case_semicolon_to_colon_like_php() {
    let rule = r"PhpCsFixer\Fixer\ControlStructure\SwitchCaseSemicolonToColonFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php
switch ($a) {
    case b(function () { return 1; });
        break;
}
"##,
        r##"<?php
switch ($a) {
    case b(function () { return 1; }):
        break;
}
"##,
    );
}

#[test]
fn no_break_comment_like_php() {
    let rule = r"PhpCsFixer\Fixer\ControlStructure\NoBreakCommentFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php
switch ($a) {
    case 1:
    /** b */
    case 2:
        break;
}
"##,
        r##"<?php
switch ($a) {
    case 1:
    /** b */
    // no break
    case 2:
        break;
}
"##,
    );
}

#[test]
fn no_leading_import_slash_like_php() {
    let rule = r"PhpCsFixer\Fixer\Import\NoLeadingImportSlashFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php
use /* a */ \B\C;
"##,
        r##"<?php
use /* a */ B\C;
"##,
    );
}

#[test]
fn cast_spaces_like_php() {
    let rule = r"PhpCsFixer\Fixer\CastNotation\CastSpacesFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php
$a = ( int ) (string)$b;
"##,
        r##"<?php
$a = (int) (string) $b;
"##,
    );
}

#[test]
fn attribute_block_no_spaces_like_php() {
    let rule = r"PhpCsFixer\Fixer\AttributeNotation\AttributeBlockNoSpacesFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php
#[ A, B ]
class C {}
#[ /* a */ A ]
class D {}
"##,
        r##"<?php
#[A, B]
class C {}
#[ /* a */ A]
class D {}
"##,
    );
}

#[test]
fn blank_line_after_namespace_like_php() {
    let rule = r"PhpCsFixer\Fixer\NamespaceNotation\BlankLineAfterNamespaceFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php
namespace A;


use B;
"##,
        r##"<?php
namespace A;

use B;
"##,
    );
    assert_fixes(
        rule,
        "",
        r##"<?php
namespace A; use B;
"##,
        r##"<?php
namespace A;

use B;
"##,
    );
}

#[test]
fn blank_lines_before_namespace_like_php() {
    let rule = r"PhpCsFixer\Fixer\NamespaceNotation\BlankLinesBeforeNamespaceFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php namespace A;
"##,
        r##"<?php

namespace A;
"##,
    );
    assert_fixes(
        rule,
        "",
        r##"<?php
/** a */ namespace A;
"##,
        r##"<?php
/** a */

namespace A;
"##,
    );
}

#[test]
fn compact_nullable_type_declaration_like_php() {
    let rule = r"PhpCsFixer\Fixer\Whitespace\CompactNullableTypeDeclarationFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php
interface A
{
    function b($c): ?  \B;
    function d(?   int $e): ? \C\D;
}
"##,
        r##"<?php
interface A
{
    function b($c): ?\B;
    function d(?int $e): ?\C\D;
}
"##,
    );
}

#[test]
fn no_multiple_statements_per_line_like_php() {
    let rule = r"PhpCsFixer\Fixer\Basic\NoMultipleStatementsPerLineFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php
foo(); bar(); /* a */ baz();
    a(); b();
"##,
        r##"<?php
foo();
bar();
/* a */ baz();
    a();
    b();
"##,
    );
}

#[test]
fn no_space_around_double_colon_like_php() {
    let rule = r"PhpCsFixer\Fixer\Operator\NoSpaceAroundDoubleColonFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php
$a = B :: c() /* d */ :: e();
"##,
        r##"<?php
$a = B::c() /* d */ ::e();
"##,
    );
}

#[test]
fn no_whitespace_in_blank_line_like_php() {
    let rule = r"PhpCsFixer\Fixer\Whitespace\NoWhitespaceInBlankLineFixer";
    assert_fixes(
        rule,
        "",
        "<?php\n$a = 1;\n    \n$b = 2;\n?>\n    <?php\n\n  ",
        r##"<?php
$a = 1;

$b = 2;
?>
    <?php

"##,
    );
}

#[test]
fn include_like_php() {
    let rule = r"PhpCsFixer\Fixer\ControlStructure\IncludeFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php
require_once('a.php');
include   'b.php';
$c = (include 'd.php');
"##,
        r##"<?php
require_once 'a.php';
include 'b.php';
$c = (include 'd.php');
"##,
    );
}

#[test]
fn types_spaces_leftovers_like_php() {
    let rule = r"PhpCsFixer\Fixer\Whitespace\TypesSpacesFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php
function a((A & B) | null $a): (A & B) | null {}
"##,
        r##"<?php
function a((A&B)|null $a): (A&B)|null {}
"##,
    );
}

#[test]
fn ordered_types_leftovers_like_php() {
    let rule = r"PhpCsFixer\Fixer\ClassNotation\OrderedTypesFixer";
    assert_fixes(
        rule,
        r#"{"null_adjustment":"always_last","sort_algorithm":"none"}"#,
        r##"<?php
function a(null|(A&B) $a) {}
"##,
        r##"<?php
function a((A&B)|null $a) {}
"##,
    );
}

#[test]
fn spaces_inside_parentheses_leftovers_like_php() {
    let rule = r"PhpCsFixer\Fixer\Whitespace\SpacesInsideParenthesesFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php
foo( $a );
if ( $b ) {
}
"##,
        r##"<?php
foo($a);
if ($b) {
}
"##,
    );
}

#[test]
fn control_structure_braces_like_php() {
    let rule = r"PhpCsFixer\Fixer\ControlStructure\ControlStructureBracesFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php
if ($a)
    foreach ($b as $c):
        d();
    endforeach;
"##,
        r##"<?php
if ($a) {
    foreach ($b as $c):
        d();
    endforeach; }
"##,
    );
}

#[test]
fn no_singleline_whitespace_before_semicolons_leftovers_like_php() {
    let rule = r"PhpCsFixer\Fixer\Semicolon\NoSinglelineWhitespaceBeforeSemicolonsFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php
foo() ;
$a = 1 /* b */ ;
"##,
        r##"<?php
foo();
$a = 1 /* b */ ;
"##,
    );
}

#[test]
fn linebreak_after_opening_tag_like_php() {
    let rule = r"PhpCsFixer\Fixer\PhpTag\LinebreakAfterOpeningTagFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php $a = 1;
$b = 2;
"##,
        r##"<?php
$a = 1;
$b = 2;
"##,
    );
    assert_fixes(
        rule,
        "",
        r##"<?php foo(); ?>
"##,
        r##"<?php foo(); ?>
"##,
    );
}

#[test]
fn no_empty_statement_like_php() {
    let rule = r"PhpCsFixer\Fixer\Semicolon\NoEmptyStatementFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php
foo();;
class A {};
if ($a) {
};
for (;;) {
}
"##,
        r##"<?php
foo();
class A {}
if ($a) {
}
for (;;) {
}
"##,
    );
}

#[test]
fn no_blank_lines_after_phpdoc_like_php() {
    let rule = r"PhpCsFixer\Fixer\Phpdoc\NoBlankLinesAfterPhpdocFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php
/** a */


function b() {}

/** c */

namespace D;
"##,
        r##"<?php
/** a */
function b() {}

/** c */

namespace D;
"##,
    );
}

#[test]
fn type_declaration_spaces_like_php() {
    let rule = r"PhpCsFixer\Fixer\Whitespace\TypeDeclarationSpacesFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php
class A
{
    public  int   $b;
    function c(string   $d) {}
}
"##,
        r##"<?php
class A
{
    public  int $b;
    function c(string $d) {}
}
"##,
    );
}

#[test]
fn trailing_comma_in_multiline_leftovers_like_php() {
    let rule = r"PhpCsFixer\Fixer\ControlStructure\TrailingCommaInMultilineFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php
$a = [
    1
];
foo(
    1
);
"##,
        r##"<?php
$a = [
    1,
];
foo(
    1
);
"##,
    );
}

#[test]
fn phpdoc_no_useless_inheritdoc_like_php() {
    let rule = r"PhpCsFixer\Fixer\Phpdoc\PhpdocNoUselessInheritdocFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php
class A
{
    /** @inheritdoc */
    function b() {}
}
class C extends D
{
    /** {@inheritdoc} */
    function b() {}
}
"##,
        r##"<?php
class A
{
    /** */
    function b() {}
}
class C extends D
{
    /** {@inheritdoc} */
    function b() {}
}
"##,
    );
}

#[test]
fn phpdoc_indent_like_php() {
    let rule = r"PhpCsFixer\Fixer\Phpdoc\PhpdocIndentFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php
class A
{
/**
 * b
 */
    function c() {}
}
"##,
        r##"<?php
class A
{
    /**
     * b
     */
    function c() {}
}
"##,
    );
}

#[test]
fn no_empty_phpdoc_like_php() {
    let rule = r"PhpCsFixer\Fixer\Phpdoc\NoEmptyPhpdocFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php
/** */
$a = 1;
/**
 *
 */
foo();
"##,
        r##"<?php
$a = 1;
foo();
"##,
    );
}

#[test]
fn no_empty_comment_like_php() {
    let rule = r"PhpCsFixer\Fixer\Comment\NoEmptyCommentFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php
//
$a = 1;
/* */
#
# b
#
foo();
"##,
        r##"<?php

$a = 1;

#
# b
#
foo();
"##,
    );
}

#[test]
fn no_short_bool_cast_like_php() {
    let rule = r"PhpCsFixer\Fixer\CastNotation\NoShortBoolCastFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php
$a = !!$b;
$c = ! /* d */ ! $e;
"##,
        r##"<?php
$a = (bool)$b;
$c = /* d */ (bool) $e;
"##,
    );
}

#[test]
fn class_attributes_separation_like_php() {
    let rule = r"PhpCsFixer\Fixer\ClassNotation\ClassAttributesSeparationFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php
class A
{
    public $b;


    public $c;
    function d() {}
    function e() {}
}
class F { public $g; function h() {} }
"##,
        r##"<?php
class A
{
    public $b;

    public $c;

    function d() {}

    function e() {}
}
class F {
 public $g;

 function h() {}
 }
"##,
    );
}

#[test]
fn align_multiline_comment_like_php() {
    let rule = r"PhpCsFixer\Fixer\Phpdoc\AlignMultilineCommentFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php
/**
* a
    * b
 */
"##,
        r##"<?php
/**
 * a
 * b
 */
"##,
    );
}

#[test]
fn phpdoc_line_span_like_php() {
    let rule = r"PhpCsFixer\Fixer\Phpdoc\PhpdocLineSpanFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php
class A
{
    /** @var int */
    private $b;
}
$c = [/** d */ function () {}];
"##,
        r##"<?php
class A
{
    /**
     * @var int
     */
    private $b;
}
$c = [/** d */ function () {}];
"##,
    );
}

#[test]
fn lambda_not_used_import_like_php() {
    let rule = r"PhpCsFixer\Fixer\FunctionNotation\LambdaNotUsedImportFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php
$a = function () use ($b, $c) { return $c; };
$d = function () use ($e) { eval('f'); };
"##,
        r##"<?php
$a = function () use ( $c) { return $c; };
$d = function () use ($e) { eval('f'); };
"##,
    );
}

#[test]
fn ternary_to_null_coalescing_like_php() {
    let rule = r"PhpCsFixer\Fixer\Operator\TernaryToNullCoalescingFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php
$a = isset($b[1]) /* c */ ? $b[1] : null;
$d = isset($this) ? $this : null;
"##,
        r##"<?php
$a = /* c */ $b[1] ?? null;
$d = isset($this) ? $this : null;
"##,
    );
}

#[test]
fn object_operator_without_whitespace_like_php() {
    let rule = r"PhpCsFixer\Fixer\Operator\ObjectOperatorWithoutWhitespaceFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php
$a  ->  b();
$a /* c */ -> d();
"##,
        r##"<?php
$a->b();
$a /* c */ ->d();
"##,
    );
}

#[test]
fn no_leading_namespace_whitespace_like_php() {
    let rule = r"PhpCsFixer\Fixer\NamespaceNotation\NoLeadingNamespaceWhitespaceFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php
  namespace A;
"##,
        r##"<?php
namespace A;
"##,
    );
    assert_fixes(
        rule,
        "",
        r##" <?php
$a = 1;    namespace\b();
"##,
        r##" <?php
$a = 1;    namespace\b();
"##,
    );
}

#[test]
fn single_line_comment_spacing_like_php() {
    let rule = r"PhpCsFixer\Fixer\Comment\SingleLineCommentSpacingFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php
//a
#b
/*c*/
/*  d   */
//
"##,
        r##"<?php
// a
# b
/* c */
/*  d */
//
"##,
    );
}

#[test]
fn magic_method_casing_like_php() {
    let rule = r"PhpCsFixer\Fixer\Casing\MagicMethodCasingFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php
class A
{
    function __TOSTRING() {}
}
function __GET() {}
$a->__INVOKE();
"##,
        r##"<?php
class A
{
    function __toString() {}
}
function __GET() {}
$a->__invoke();
"##,
    );
}

#[test]
fn switch_continue_to_break_like_php() {
    let rule = r"PhpCsFixer\Fixer\ControlStructure\SwitchContinueToBreakFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php
while ($a) {
    switch ($b) {
        case 1:
            continue;
        case 2:
            if ($c) {
                continue 1;
            }
            continue 2;
    }
}
"##,
        r##"<?php
while ($a) {
    switch ($b) {
        case 1:
            break;
        case 2:
            if ($c) {
                break 1;
            }
            continue 2;
    }
}
"##,
    );
}

#[test]
fn no_useless_return_like_php() {
    let rule = r"PhpCsFixer\Fixer\ReturnNotation\NoUselessReturnFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php
function a()
{
    b();
    return;
}
function c()
{
    if ($d) return;
}
"##,
        "<?php\nfunction a()\n{\n    b();\n    \n}\nfunction c()\n{\n    if ($d) return;\n}\n",
    );
}

#[test]
fn nullable_type_declaration_for_default_null_value_like_php() {
    let rule = r"PhpCsFixer\Fixer\FunctionNotation\NullableTypeDeclarationForDefaultNullValueFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php
function a(int /* b */ $c = /* d */ null, $e = null) {}
"##,
        r##"<?php
function a(?int /* b */ $c = /* d */ null, $e = null) {}
"##,
    );
}

#[test]
fn concat_space_like_php() {
    let rule = r"PhpCsFixer\Fixer\Operator\ConcatSpaceFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php
$a = 1 . 2;
$b = 1.5 . $c . 'd' . /* e */ $f;
"##,
        r##"<?php
$a = 1 . 2;
$b = 1.5.$c.'d'. /* e */ $f;
"##,
    );
}

#[test]
fn no_null_property_initialization_like_php() {
    let rule = r"PhpCsFixer\Fixer\ClassNotation\NoNullPropertyInitializationFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php
class A
{
    public $a = 1, $b = null, $c = 'd', $e = NULL;
}
"##,
        r##"<?php
class A
{
    public $a = 1, $b, $c = 'd', $e;
}
"##,
    );
}

#[test]
fn standardize_increment_like_php() {
    let rule = r"PhpCsFixer\Fixer\Operator\StandardizeIncrementFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php
$a += 1;
$$b -= 1;
$c::$d += 1;
${$e} += 1 ?>
"##,
        r##"<?php
++$a;
--$$b;
++$c::$d;
++${$e} ?>
"##,
    );
}

#[test]
fn native_type_declaration_casing_like_php() {
    let rule = r"PhpCsFixer\Fixer\Casing\NativeTypeDeclarationCasingFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php
class A
{
    const INT B = 1;
    private ?String $c;
    function d(Bool|NULL $e): Void {}
}
"##,
        r##"<?php
class A
{
    const int B = 1;
    private ?string $c;
    function d(bool|null $e): void {}
}
"##,
    );
}

#[test]
fn assign_null_coalescing_to_coalesce_equal_like_php() {
    let rule = r"PhpCsFixer\Fixer\Operator\AssignNullCoalescingToCoalesceEqualFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php
$a->b['c'] = $a->b['c'] ?? 1;
$d = $d ?? $e ? 1 : 2;
"##,
        r##"<?php
$a->b['c'] ??= 1;
$d = $d ?? $e ? 1 : 2;
"##,
    );
}

#[test]
fn long_to_shorthand_operator_like_php() {
    let rule = r"PhpCsFixer\Fixer\Operator\LongToShorthandOperatorFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php
$a->b = $a->b + 1;
$c = 2 * $c;
$d = 1 - $d;
foo($e = $e . 'f');
"##,
        r##"<?php
$a->b += 1;
$c *= 2  ;
$d = 1 - $d;
foo($e .= 'f');
"##,
    );
}

#[test]
fn no_extra_blank_lines_like_php() {
    let rule = r"PhpCsFixer\Fixer\Whitespace\NoExtraBlankLinesFixer";
    assert_fixes(
        rule,
        "",
        "<?php\r\n$a = 1;\r\n\r\n\r\n$b = 2;\r\n",
        "<?php\r\n$a = 1;\r\n\r\n$b = 2;\r\n",
    );
    assert_fixes(
        rule,
        "",
        "<?php\n$a = 1;\n    \n    \n$b = 2;\n",
        "<?php\n$a = 1;\n    \n    $b = 2;\n",
    );
}

#[test]
fn heredoc_to_nowdoc_like_php() {
    let rule = r"PhpCsFixer\Fixer\StringNotation\HeredocToNowdocFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php
$a = <<<A
b \$c \\ d
A;
$e = <<<"F"
5$
F;
$g = <<<H
\n
H;
"##,
        r##"<?php
$a = <<<'A'
b $c \ d
A;
$e = <<<'F'
5$
F;
$g = <<<H
\n
H;
"##,
    );
}

#[test]
fn no_superfluous_phpdoc_tags_like_php() {
    let rule = r"PhpCsFixer\Fixer\Phpdoc\NoSuperfluousPhpdocTagsFixer";
    assert_fixes(
        rule,
        r#"{"remove_inheritdoc":true}"#,
        r##"<?php
/**
 * @final
 */
final class A
{
    /** {@inheritdoc} */
    public function b() {}
}
/** @return int */
fn (): int => 1;
/** {@inheritdoc} */
"##,
        r##"<?php
/**
 */
final class A
{
    /** */
    public function b() {}
}
/**  */
fn (): int => 1;
/** {@inheritdoc} */
"##,
    );
}

#[test]
fn protected_to_private_like_php() {
    let rule = r"PhpCsFixer\Fixer\ClassNotation\ProtectedToPrivateFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php
enum A
{
    protected const B = 1;
}
final class C
{
    final protected const D = 1;
    protected $e;
}
final readonly class F
{
    protected int $g;
}
"##,
        r##"<?php
enum A
{
    private const B = 1;
}
final class C
{
    final protected const D = 1;
    private $e;
}
final readonly class F
{
    private int $g;
}
"##,
    );
}

#[test]
fn php_unit_method_casing_like_php() {
    let rule = r"PhpCsFixer\Fixer\PhpUnit\PhpUnitMethodCasingFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php
class ATest extends TestCase
{
    /**
     * @depends Foo_Test::test_b
     */
    public function test_a() {}

    #[\PHPUnit\Framework\Attributes\Test]
    /** c */
    public function it_d() {}
}
"##,
        r##"<?php
class ATest extends TestCase
{
    /**
     * @depends Foo_Test::testB
     */
    public function testA() {}

    #[\PHPUnit\Framework\Attributes\Test]
    /** c */
    public function itD() {}
}
"##,
    );
}

#[test]
fn self_static_accessor_like_php() {
    let rule = r"PhpCsFixer\Fixer\ClassNotation\SelfStaticAccessorFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php
final class A
{
    function b($c)
    {
        $d = function () { return static::class; };

        return $c instanceof static ? new /* e */ static() : static /* f */ ::G;
    }
}
$h = new class { function i() { return static::J; } };
"##,
        r##"<?php
final class A
{
    function b($c)
    {
        $d = function () { return static::class; };

        return $c instanceof self ? new /* e */ self() : self /* f */ ::G;
    }
}
$h = new class { function i() { return self::J; } };
"##,
    );
}

#[test]
fn function_to_constant_like_php() {
    let rule = r"PhpCsFixer\Fixer\LanguageConstruct\FunctionToConstantFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php
class A
{
    function b()
    {
        return [\get_class((($this))), get_class(/* c */), \phpversion(/* d */)];
    }
}
"##,
        r##"<?php
class A
{
    function b()
    {
        return [static::class, self::class/* c */, \PHP_VERSION/* d */];
    }
}
"##,
    );
}

#[test]
fn class_reference_name_casing_like_php() {
    let rule = r"PhpCsFixer\Fixer\Casing\ClassReferenceNameCasingFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php
use A\runtimeexception;

new exception();
new runtimeexception();
class B extends logicexception {}
"##,
        r##"<?php
use A\runtimeexception;

new Exception();
new runtimeexception();
class B extends LogicException {}
"##,
    );
    assert_fixes(
        rule,
        "",
        r##"<?php
namespace A;

new exception();
new \exception();
"##,
        r##"<?php
namespace A;

new exception();
new \Exception();
"##,
    );
}

#[test]
fn no_mixed_echo_print_like_php() {
    let rule = r"PhpCsFixer\Fixer\Alias\NoMixedEchoPrintFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php
// a
print 'b';
$c = print 'd';
"##,
        r##"<?php
// a
echo 'b';
$c = print 'd';
"##,
    );
}

#[test]
fn native_function_casing_like_php() {
    let rule = r"PhpCsFixer\Fixer\Casing\NativeFunctionCasingFixer";
    assert_fixes(
        rule,
        "",
        r##"<?php
fileSize($a);
Trigger_Error /* b */ ('c');
"##,
        r##"<?php
filesize($a);
trigger_error /* b */ ('c');
"##,
    );
}

#[test]
fn phpdoc_scalar_like_php() {
    let rule = r"PhpCsFixer\Fixer\Phpdoc\PhpdocScalarFixer";
    assert_fixes(
        rule,
        "",
        "<?php\n/** @a\n * @var boolean b */\n$a = 1;\n/** @var integer\n */\n$b = 1;\n/**\n * @Param boolean $f\n */\nfunction g($f) {}\n",
        "<?php\n/** @a\n * @var bool b */\n$a = 1;\n/** @var int\n */\n$b = 1;\n/**\n * @Param boolean $f\n */\nfunction g($f) {}\n",
    );
}

#[test]
fn phpdoc_types_like_php() {
    let rule = r"PhpCsFixer\Fixer\Phpdoc\PhpdocTypesFixer";
    assert_fixes(
        rule,
        "",
        "<?php\n/** @param INT $c\n * @param Array $d\n * @return INT|null */\nfunction e($c, $d) {}\n",
        "<?php\n/** @param int $c\n * @param array $d\n * @return int|null */\nfunction e($c, $d) {}\n",
    );
}

#[test]
fn spaces_after_line_comment_are_whitespace() {
    let rule = r"PhpCsFixer\Fixer\Whitespace\NoTrailingWhitespaceFixer";
    assert_fixes(
        rule,
        "",
        "<?php\n// a \n$b = 1; # c\t\n",
        "<?php\n// a\n$b = 1; # c\n",
    );
    let rule = r"Symplify\CodingStandard\Fixer\Commenting\RemoveUselessDefaultCommentFixer";
    assert_fixes(
        rule,
        "",
        "<?php\nfunction a()\n{\n    // TODO: Implement a() method. \n    return 1;\n}\n",
        "<?php\nfunction a()\n{\n     \n    return 1;\n}\n",
    );
}

#[test]
fn increment_style_keeps_cast() {
    let rule = r"PhpCsFixer\Fixer\Operator\IncrementStyleFixer";
    assert_fixes(
        rule,
        r#"{"style": "post"}"#,
        "<?php\n$b = (string) ++$a;\nif ($a) ++$b;\n",
        "<?php\n$b = (string) ++$a;\nif ($a) $b++;\n",
    );
}

#[test]
fn class_reference_name_casing_keeps_named_arguments() {
    let rule = r"PhpCsFixer\Fixer\Casing\ClassReferenceNameCasingFixer";
    assert_fixes(
        rule,
        "",
        "<?php\nfoo(1, locale: 2, closure: 3);\n$a = new \\DOMXpath($b);\n",
        "<?php\nfoo(1, locale: 2, closure: 3);\n$a = new \\DOMXPath($b);\n",
    );
}

#[test]
fn ordered_traits_keep_spaces_in_place() {
    let rule = r"PhpCsFixer\Fixer\ClassNotation\OrderedTraitsFixer";
    assert_fixes(
        rule,
        "",
        "<?php\nclass A {\n    use C, B {\n        a as b;\n    }\n    use E /* e */, D;\n}\n",
        "<?php\nclass A {\n    use B, C {\n        a as b;\n    }\n    use D /* e */, E;\n}\n",
    );
}

#[test]
fn trailing_comma_in_array_of_list_method() {
    let rule = r"PhpCsFixer\Fixer\ControlStructure\TrailingCommaInMultilineFixer";
    assert_fixes(
        rule,
        "",
        "<?php\n[$a] = $b->list([\n    1\n]);\n",
        "<?php\n[$a] = $b->list([\n    1,\n]);\n",
    );
}

#[test]
fn blank_line_after_strict_types_before_comment() {
    let rule = r"Symplify\CodingStandard\Fixer\Strict\BlankLineAfterStrictTypesFixer";
    assert_fixes(
        rule,
        "",
        "<?php declare(strict_types=1); // a\n\necho 1;\n",
        "<?php declare(strict_types=1);\n\n// a\n\necho 1;\n",
    );
    assert_fixes(
        rule,
        "",
        "<?php\ndeclare(strict_types=1);namespace A;\n",
        "<?php\ndeclare(strict_types=1);\n\nnamespace A;\n",
    );
}

#[test]
fn phpdoc_line_span_only_expands_elements() {
    let rule = r"PhpCsFixer\Fixer\Phpdoc\PhpdocLineSpanFixer";
    assert_fixes(
        rule,
        "",
        "<?php\n/** a */\nconst A = 1;\n/** b */\nreturn new class {\n    /** c */\n    const C = 1;\n};\n",
        "<?php\n/** a */\nconst A = 1;\n/** b */\nreturn new class {\n    /**\n     * c\n     */\n    const C = 1;\n};\n",
    );
}

#[test]
fn phpdoc_align_method_signature_before_space() {
    let rule = r"PhpCsFixer\Fixer\Phpdoc\PhpdocAlignFixer";
    assert_fixes(
        rule,
        r#"{"align": "left"}"#,
        "<?php\n/**\n * @method  A one($b = null) See [[C::one()]] for more.\n */\nclass D {}\n",
        "<?php\n/**\n * @method A one($b = null) See [[C::one()]] for more.\n */\nclass D {}\n",
    );
}

#[test]
fn method_chaining_indentation_after_html() {
    let rule = r"PhpCsFixer\Fixer\Whitespace\MethodChainingIndentationFixer";
    assert_fixes(
        rule,
        "",
        "<div>\n    <?php $a\n->b()\n  ->c(); ?>\n</div>\n",
        "<div>\n    <?php $a\n        ->b()\n        ->c(); ?>\n</div>\n",
    );
}

#[test]
fn no_useless_concat_operator_keeps_line_break_on_the_right() {
    let rule = r"PhpCsFixer\Fixer\Operator\NoUselessConcatOperatorFixer";
    assert_fixes(
        rule,
        "",
        "<?php\n$a = 'b\n' . 'c';\n$a = 'b' . 'c' . 'd\n' . 'e';\n",
        "<?php\n$a = 'b\nc';\n$a = 'bc' . 'd\ne';\n",
    );
}

#[test]
fn no_whitespace_in_empty_array_keeps_offset() {
    let rule = r"PhpCsFixer\Fixer\ArrayNotation\NoWhitespaceInEmptyArrayFixer";
    assert_fixes(rule, "", "<?php $a[ ] = [ ];\n", "<?php $a[ ] = [];\n");
}

#[test]
fn line_length_breaks_like_symplify() {
    let rule = r"Symplify\CodingStandard\Fixer\LineLength\LineLengthFixer";
    assert_fixes(
        rule,
        "",
        "<?php\nclass A\n{\n    public function a()\n    {\n        self::assertSame(['message' => 'some message', 'path' => ['path', 3, 'to', 'field']], FormattedError::createFromException($error));\n        $this->insertRecord(['type' => 'SOA', 'content' => 'ns1.example.com. hostmaster.example.com. 2026123101 7200 1800 1209600']);\n        insertRecord('some_table_name', ['type' => 'SOA', 'content' => 'ns1.example.com. hostmaster.example.com. 2026123101']);\n    }\n}\n",
        "<?php\nclass A\n{\n    public function a()\n    {\n        self::assertSame([\n            'message' => 'some message', 'path' => ['path', 3, 'to', 'field']],\n            FormattedError::createFromException($error)\n        );\n        $this->insertRecord(\n            ['type' => 'SOA', 'content' => 'ns1.example.com. hostmaster.example.com. 2026123101 7200 1800 1209600']\n        );\n        insertRecord(\n            'some_table_name',\n            ['type' => 'SOA', 'content' => 'ns1.example.com. hostmaster.example.com. 2026123101']\n        );\n    }\n}\n",
    );
    assert_fixes(
        rule,
        "",
        "<?php\necho json_encode(array ('None' => translate('None'), 'View' => translate('View'), 'Edit' => translate('Edit'), 'Create' => 1));\n",
        "<?php\necho json_encode(array\n     ('None' => translate('None'), 'View' => translate('View'), 'Edit' => translate('Edit'), 'Create' => 1)\n);\n",
    );
    assert_fixes(
        rule,
        "",
        "<?php\nfoo(\n    1,\n    (float )$a,\n    new class implements B\n    {\n        public $c;\n    }\n);\nfunction bar(\n    $a, #[ A,\n    B\n    ] $b) {}\n",
        "<?php\nfoo(1, (float )$a, new class implements B {\n        public $c;\n    });\nfunction bar($a, #[ A, B] $b) {}\n",
    );
}

#[test]
fn covers_attribute_before_other_ones() {
    let rule = r"PhpCsFixer\Fixer\PhpUnit\PhpUnitTestClassRequiresCoversFixer";
    assert_fixes(
        rule,
        "",
        "<?php\n\nuse PHPUnit\\Framework\\Attributes\\CoversClass;\nuse PHPUnit\\Framework\\Attributes\\UsesClass;\n\n#[CoversClass(A::class)]\n#[UsesClass(B::class)]\nfinal class ATest extends \\PHPUnit\\Framework\\TestCase {}\n",
        "<?php\n\nuse PHPUnit\\Framework\\Attributes\\CoversClass;\nuse PHPUnit\\Framework\\Attributes\\UsesClass;\n\n#[CoversClass(A::class)]\n#[UsesClass(B::class)]\nfinal class ATest extends \\PHPUnit\\Framework\\TestCase {}\n",
    );
}

#[test]
fn no_named_arguments_after_line_comment() {
    let rule = r"PhpCsFixer\Fixer\Phpdoc\PhpdocTagNoNamedArgumentsFixer";
    assert_fixes(
        rule,
        "",
        "<?php\n\n// a comment\nclass A {}\n",
        "<?php\n\n// a comment\n/**\n * @no-named-arguments\n */\nclass A {}\n",
    );
    assert_fixes(
        rule,
        "",
        "<?php class A {}\n",
        "<?php \n/**\n * @no-named-arguments\n */\nclass A {}\n",
    );
}

#[test]
fn namespace_after_windows_line_breaks() {
    let rule = r"PhpCsFixer\Fixer\NamespaceNotation\NoBlankLinesBeforeNamespaceFixer";
    assert_fixes(
        rule,
        "",
        "<?php\r\n\r\nnamespace A;\r\n",
        "<?php\nnamespace A;\r\n",
    );
    assert_fixes(
        rule,
        "",
        "<?php\n\n\nnamespace A;\n",
        "<?php\nnamespace A;\n",
    );
}

#[test]
fn single_blank_line_before_namespace_on_the_tag_line() {
    let rule = r"PhpCsFixer\Fixer\NamespaceNotation\SingleBlankLineBeforeNamespaceFixer";
    assert_fixes(rule, "", "<?php namespace A;\n", "<?php\n\nnamespace A;\n");
    assert_fixes(
        rule,
        "",
        "<?php\r\n\r\nnamespace A;\r\n",
        "<?php\r\n\r\nnamespace A;\r\n",
    );
    assert_fixes(
        rule,
        "",
        "<?php\n// a\nnamespace A;\n",
        "<?php\n// a\n\nnamespace A;\n",
    );
}

#[test]
fn header_comment_after_windows_line_break() {
    let rule = r"PhpCsFixer\Fixer\Comment\HeaderCommentFixer";
    assert_fixes(
        rule,
        r#"{"header":"Hi."}"#,
        "<?php\r\n/* old */\r\n\r\nnamespace A;\r\n",
        "<?php\r\n\n/*\n * Hi.\n */\n\r\nnamespace A;\r\n",
    );
    assert_fixes(
        rule,
        r#"{"header":"Hi."}"#,
        "<?php $a = 1;\n",
        "<?php\n\n/*\n * Hi.\n */\n\n$a = 1;\n",
    );
    assert_fixes(
        rule,
        r#"{"header":"Hi."}"#,
        "<?php\n/* old */\n\n/**\n * Doc\n */\nfoo();\n",
        "<?php\n\n/*\n * Hi.\n */\n\n/**\n * Doc\n */\nfoo();\n",
    );
}

#[test]
fn phpdoc_array_type_on_the_last_line() {
    let rule = r"PhpCsFixer\Fixer\Phpdoc\PhpdocArrayTypeFixer";
    assert_fixes(
        rule,
        "",
        "<?php\nclass A\n{\n    /** @prop\n     * @var int[]|null The marks */\n    private $a;\n}\n",
        "<?php\nclass A\n{\n    /** @prop\n     * @var array<int>|null The marks */\n    private $a;\n}\n",
    );
}

#[test]
fn phpdoc_list_type_over_lines() {
    let rule = r"PhpCsFixer\Fixer\Phpdoc\PhpdocListTypeFixer";
    assert_fixes(
        rule,
        "",
        "<?php\n/**\n * @param array<array{id: int,\n *     name: string, tags: array<string>}> $a\n * @param array{id: int,\n *     map: array<int, string>} $b\n */\nfunction a($a, $b) {}\n",
        "<?php\n/**\n * @param list<array{id: int,\n *     name: string, tags: list<string>}> $a\n * @param array{id: int,\n *     map: array<int, string>} $b\n */\nfunction a($a, $b) {}\n",
    );
}

#[test]
fn phpdoc_to_comment_before_import() {
    let rule = r"PhpCsFixer\Fixer\Phpdoc\PhpdocToCommentFixer";
    assert_fixes(
        rule,
        "",
        "<?php\n\nnamespace A;\n\n/**\n * License\n */\n\nuse B\\C;\n\nclass D\n{\n    /** @use E<int> */\n    use E;\n}\n",
        "<?php\n\nnamespace A;\n\n/*\n * License\n */\n\nuse B\\C;\n\nclass D\n{\n    /** @use E<int> */\n    use E;\n}\n",
    );
}

#[test]
fn arrow_function_with_dynamic_name() {
    let rule = r"PhpCsFixer\Fixer\FunctionNotation\UseArrowFunctionsFixer";
    assert_fixes(
        rule,
        "",
        "<?php\n$a = function () use ($b) { return $this->c->{$b}(1); };\n$a = function () { return match (1) { 1 => 2 }; };\n",
        "<?php\n$a = fn () => $this->c->{$b}(1);\n$a = function () { return match (1) { 1 => 2 }; };\n",
    );
}

#[test]
fn null_return_in_parentheses() {
    let rule = r"PhpCsFixer\Fixer\ReturnNotation\SimplifiedNullReturnFixer";
    assert_fixes(
        rule,
        "",
        "<?php\nfunction a() { return (null); }\nfunction b() { return /* a */ null /* b */; }\nfunction c(): Foo { return null; }\nfunction d(): void { return null; }\nreturn null ?>\n",
        "<?php\nfunction a() { return; }\nfunction b() { return /* a */ /* b */; }\nfunction c(): Foo { return null; }\nfunction d(): void { return; }\nreturn ?>\n",
    );
}

#[test]
fn attribute_remove_drops_trailing_comma() {
    let rule = r"PhpCsFixer\Fixer\AttributeNotation\GeneralAttributeRemoveFixer";
    assert_fixes(
        rule,
        "",
        "<?php\n#[A(1), B,]\nclass C {}\n",
        "<?php\n#[A(1), B]\nclass C {}\n",
    );
}

#[test]
fn group_import_place_of_functions() {
    let rule = r"PhpCsFixer\Fixer\Import\GroupImportFixer";
    assert_fixes(
        rule,
        "",
        "<?php\n\nnamespace A;\n\nuse Sentry\\Breadcrumb;\nuse Sentry\\EventType;\nuse Sentry\\Laravel\\Integration;\nuse function Sentry\\captureException;\nuse function Sentry\\addBreadcrumb;\n\nclass B {}\n",
        "<?php\n\nnamespace A;\n\nuse Sentry\\{Breadcrumb, EventType};\nuse Sentry\\Laravel\\Integration;\nuse function Sentry\\{addBreadcrumb, captureException};\nclass B {}\n",
    );
}

#[test]
fn final_internal_class_with_windows_line_breaks() {
    let rule = r"PhpCsFixer\Fixer\ClassNotation\FinalInternalClassFixer";
    assert_fixes(
        rule,
        "",
        "<?php\r\n/**\r\n * @internal\r\n */\r\nclass A {}\r\n",
        "<?php\r\n/**\r\n * @internal\r\n */\r\nfinal class A {}\r\n",
    );
}

#[test]
fn single_line_throw_keeps_space_in_array() {
    let rule = r"PhpCsFixer\Fixer\FunctionNotation\SingleLineThrowFixer";
    assert_fixes(
        rule,
        "",
        "<?php\nthrow new A([\n    'a' => 1,\n    'b' => $c[\n        1\n    ],\n]);\n",
        "<?php\nthrow new A([ 'a' => 1, 'b' => $c[1], ]);\n",
    );
}

#[test]
fn return_assignment_of_definition() {
    let rule = r"PhpCsFixer\Fixer\ReturnNotation\ReturnAssignmentFixer";
    assert_fixes(
        rule,
        "",
        "<?php\nfunction a() {\n    $a = function () use ($b) { return 1; };\n    return $a;\n}\nfunction b() {\n    $a = new class(1) extends B { public $c; };\n    return $a;\n}\nfunction c($b) {\n    $a = match ($b) { 1 => 2, default => 3 };\n    return $a;\n}\nfunction d($b) {\n    if ($b) { $a = 1; }\n    return $a;\n}\n",
        "<?php\nfunction a() {\n    return function () use ($b) { return 1; };\n}\nfunction b() {\n    return new class(1) extends B { public $c; };\n}\nfunction c($b) {\n    return match ($b) { 1 => 2, default => 3 };\n}\nfunction d($b) {\n    if ($b) { $a = 1; }\n    return $a;\n}\n",
    );
}

#[test]
fn native_function_type_casing_of_nullable() {
    let rule = r"PhpCsFixer\Fixer\Casing\NativeFunctionTypeDeclarationCasingFixer";
    assert_fixes(
        rule,
        "",
        "<?php class A { STATIC $a; function a(): ?/* */INT {} }\n",
        "<?php class A { static $a; function a(): ?/* */int {} }\n",
    );
    assert_fixes(
        rule,
        "",
        "<?php return fn ((A&B)|C|null $c): (X&Y)|Z|NULL => 1;\n",
        "<?php return fn ((A&B)|C|null $c): (X&Y)|Z|null => 1;\n",
    );
}

#[test]
fn native_function_casing_keeps_exit() {
    let rule = r"PhpCsFixer\Fixer\Casing\NativeFunctionCasingFixer";
    assert_fixes(
        rule,
        "",
        "<?php\nSTRLEN($a);\nEXIT(1);\nDIE(1);\n",
        "<?php\nstrlen($a);\nEXIT(1);\nDIE(1);\n",
    );
}

#[test]
fn no_binary_string_keeps_uppercase_prefix_of_interpolated_string() {
    let rule = r"PhpCsFixer\Fixer\StringNotation\NoBinaryStringFixer";
    assert_fixes(
        rule,
        "",
        "<?php\n$a = B\"foo $b\";\n$a = b\"foo $b\";\n$a = B'foo';\n",
        "<?php\n$a = B\"foo $b\";\n$a = \"foo $b\";\n$a = 'foo';\n",
    );
}

#[test]
fn not_operator_with_space_after_tag() {
    let rule = r"PhpCsFixer\Fixer\Operator\NotOperatorWithSpaceFixer";
    assert_fixes(rule, "", "<?php !$a;\n", "<?php  ! $a;\n");
    assert_fixes(rule, "", "<?php\n!$a;\n", "<?php\n ! $a;\n");
}

#[test]
fn new_with_parentheses_variable_variable() {
    let rule = r"PhpCsFixer\Fixer\Operator\NewWithParenthesesFixer";
    assert_fixes(
        rule,
        "",
        "<?php\n$a = (new $$b)->c;\n$a = new ${'b'};\n",
        "<?php\n$a = (new $$b())->c;\n$a = new ${'b'}();\n",
    );
}

#[test]
fn method_argument_space_comma_on_its_own_line() {
    let rule = r"PhpCsFixer\Fixer\FunctionNotation\MethodArgumentSpaceFixer";
    assert_fixes(
        rule,
        r#"{"on_multiline":"ignore"}"#,
        "<?php\nfoo(1\n,2);\nfoo(<<<A\na\nA\n, 2);\n",
        "<?php\nfoo(1, 2);\nfoo(<<<A\na\nA\n, 2);\n",
    );
}
