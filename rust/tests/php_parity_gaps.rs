//! Cases where ecs-rust differed from PHP ECS, with the output PHP ECS with
//! PHP-CS-Fixer 3.95.33 gives for each.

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
