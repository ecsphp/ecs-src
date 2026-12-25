package rules

import "testing"

// Cases where blink differed from PHP ECS; every expected output is what PHP ECS
// with PHP-CS-Fixer 3.95.33 produces for the input.

func TestNewWithParenthesesBeforePipe(t *testing.T) {
	t.Parallel()
	aliasRunUpstreamCases(t, NewWithParentheses{}, []aliasUpstreamCase{
		{"pipe to first-class callable", nil, "<?php\n$a = new X |> foo(...);\n", "<?php\n$a = new X |> foo(...);\n"},
		{"pipe chain", nil, "<?php\n$a = new X |> foo(...) |> bar(...);\n", "<?php\n$a = new X |> foo(...) |> bar(...);\n"},
		{"new on the right of a pipe", nil, "<?php\n$a = $x |> new X;\n", "<?php\n$a = $x |> new X();\n"},
		{"pipe in array", nil, "<?php\n$a = [new X |> foo(...), new Y];\n", "<?php\n$a = [new X |> foo(...), new Y()];\n"},
		{"dynamic class before pipe", nil, "<?php\n$a = new $x |> foo(...);\n", "<?php\n$a = new $x |> foo(...);\n"},
		{"pipe on next line", nil, "<?php\n$a = new X\n    |> foo(...);\n", "<?php\n$a = new X\n    |> foo(...);\n"},
		{"comment before pipe", nil, "<?php\n$a = new X /* c */ |> foo(...);\n", "<?php\n$a = new X /* c */ |> foo(...);\n"},
		{"qualified name before pipe", nil, "<?php\n$a = new A\\B |> foo(...);\n", "<?php\n$a = new A\\B |> foo(...);\n"},
		{"static before pipe", nil, "<?php\n$a = new static |> foo(...);\n", "<?php\n$a = new static |> foo(...);\n"},
		{"no space after pipe", nil, "<?php\n$a = new X |>foo(...);\n", "<?php\n$a = new X |>foo(...);\n"},
		{"pipe to method callable", nil, "<?php\n$a = new X |> $f->g(...);\n", "<?php\n$a = new X |> $f->g(...);\n"},
		{"pipe to static callable", nil, "<?php\n$a = new X |> A::b(...);\n", "<?php\n$a = new X |> A::b(...);\n"},
		{"pipe to parenthesized arrow function", nil, "<?php\n$a = new X |> (fn ($x) => $x);\n", "<?php\n$a = new X |> (fn ($x) => $x);\n"},
		{"anonymous class before pipe", nil, "<?php\n$a = new class {} |> foo(...);\n", "<?php\n$a = new class() {} |> foo(...);\n"},
		{"bitwise or is no pipe", nil, "<?php\n$a = new X | $b;\n", "<?php\n$a = new X() | $b;\n"},
		{"pipe, named_class off", map[string]any{"named_class": false}, "<?php\n$a = new X() |> foo(...);\n$b = new X () |> foo(...);\n$c = $x |> new X();\n", "<?php\n$a = new X |> foo(...);\n$b = new X  |> foo(...);\n$c = $x |> new X;\n"},
	})
}

func TestNewWithParenthesesReadonlyAnonymousClass(t *testing.T) {
	t.Parallel()
	aliasRunUpstreamCases(t, NewWithParentheses{}, []aliasUpstreamCase{
		{"readonly class", nil, "<?php\n$a = new readonly class {};\n", "<?php\n$a = new readonly class() {};\n"},
		{"readonly class, anonymous_class off", map[string]any{"anonymous_class": false}, "<?php\n$a = new readonly class () {};\n", "<?php\n$a = new readonly class  {};\n"},
	})
}

func TestNewWithParenthesesAnonymousClassWhitespace(t *testing.T) {
	t.Parallel()
	aliasRunUpstreamCases(t, NewWithParentheses{}, []aliasUpstreamCase{
		{"space on both sides", map[string]any{"anonymous_class": false}, "<?php\n$a = new class () {};\n", "<?php\n$a = new class  {};\n"},
		{"space behind", map[string]any{"anonymous_class": false}, "<?php\n$a = new class() {};\n", "<?php\n$a = new class {};\n"},
		{"two spaces on both sides", map[string]any{"anonymous_class": false}, "<?php\n$a = new class  ()  {};\n", "<?php\n$a = new class    {};\n"},
		{"arguments stay", map[string]any{"anonymous_class": false}, "<?php\n$a = new class (1) {};\n", "<?php\n$a = new class (1) {};\n"},
		{"extends", map[string]any{"anonymous_class": false}, "<?php\n$a = new class () extends A {};\n", "<?php\n$a = new class  extends A {};\n"},
		{"extends and implements", map[string]any{"anonymous_class": false}, "<?php\n$a = new class() extends A implements B {};\n", "<?php\n$a = new class extends A implements B {};\n"},
		{"comment", map[string]any{"anonymous_class": false}, "<?php\n$a = new class /* c */ () {};\n", "<?php\n$a = new class /* c */  {};\n"},
		{"space inside", map[string]any{"anonymous_class": false}, "<?php\n$a = new class ( ) {};\n", "<?php\n$a = new class   {};\n"},
		{"line break before", map[string]any{"anonymous_class": false}, "<?php\n$a = new class\n() {};\n", "<?php\n$a = new class\n {};\n"},
		{"line break behind", map[string]any{"anonymous_class": false}, "<?php\n$a = new class ()\n{};\n", "<?php\n$a = new class \n{};\n"},
		{"no parentheses", map[string]any{"anonymous_class": false}, "<?php\n$a = new class {};\n", "<?php\n$a = new class {};\n"},
		{"attribute", map[string]any{"anonymous_class": false}, "<?php\n$a = new #[A] class () {};\n", "<?php\n$a = new #[A] class  {};\n"},
		{"no space", map[string]any{"anonymous_class": false}, "<?php\n$a = new class(){};\n", "<?php\n$a = new class{};\n"},
		{"named class stays", map[string]any{"anonymous_class": false}, "<?php\n$a = new class () {};\n$b = new X;\n", "<?php\n$a = new class  {};\n$b = new X();\n"},
	})
}

func TestClassAttributesSeparationClosureInAnonymousClassArguments(t *testing.T) {
	t.Parallel()
	aliasRunUpstreamCases(t, ClassAttributesSeparation{}, []aliasUpstreamCase{
		{"closure argument", nil, "<?php\n$a = new class(function () { return 1; }) {\n    public $a;\n    public $b;\n    public function foo() {}\n    public function bar() {}\n};\n", "<?php\n$a = new class(function () { return 1; }) {\n    public $a;\n    public $b;\n    public function foo() {}\n    public function bar() {}\n};\n"},
		{"static closure argument", nil, "<?php\n$a = new class(static function () { return 1; }) {\n    public $a;\n    public $b;\n    public function foo() {}\n    public function bar() {}\n};\n", "<?php\n$a = new class(static function () { return 1; }) {\n    public $a;\n    public $b;\n    public function foo() {}\n    public function bar() {}\n};\n"},
		{"closure in call in arguments", nil, "<?php\n$a = new class([1], foo(function () {})) {\n    public $a;\n    public $b;\n    public function foo() {}\n    public function bar() {}\n};\n", "<?php\n$a = new class([1], foo(function () {})) {\n    public $a;\n    public $b;\n    public function foo() {}\n    public function bar() {}\n};\n"},
		{"closure argument and extends", nil, "<?php\n$a = new class(function () { $x = 1; }, 2) extends Foo {\n    public $a;\n    public $b;\n    public function foo() {}\n    public function bar() {}\n};\n", "<?php\n$a = new class(function () { $x = 1; }, 2) extends Foo {\n    public $a;\n    public $b;\n    public function foo() {}\n    public function bar() {}\n};\n"},
		{"match argument", nil, "<?php\n$a = new class(match($a) { 1 => 2 }) {\n    public $a;\n    public $b;\n    public function foo() {}\n    public function bar() {}\n};\n", "<?php\n$a = new class(match($a) { 1 => 2 }) {\n    public $a;\n    public $b;\n    public function foo() {}\n    public function bar() {}\n};\n"},
		{"arrow function argument", nil, "<?php\n$a = new class(fn () => 1) {\n    public $a;\n    public $b;\n    public function foo() {}\n    public function bar() {}\n};\n", "<?php\n$a = new class(fn () => 1) {\n    public $a;\n\n    public $b;\n\n    public function foo() {}\n\n    public function bar() {}\n};\n"},
		{"plain argument", nil, "<?php\n$a = new class(1) {\n    public $a;\n    public $b;\n    public function foo() {}\n    public function bar() {}\n};\n", "<?php\n$a = new class(1) {\n    public $a;\n\n    public $b;\n\n    public function foo() {}\n\n    public function bar() {}\n};\n"},
		{"no arguments", nil, "<?php\n$a = new class() {\n    public $a;\n    public $b;\n    public function foo() {}\n    public function bar() {}\n};\n", "<?php\n$a = new class() {\n    public $a;\n\n    public $b;\n\n    public function foo() {}\n\n    public function bar() {}\n};\n"},
		{"dynamic property argument", nil, "<?php\n$a = new class($a->{'b'}, ${'c'}) {\n    public $a;\n    public $b;\n    public function foo() {}\n    public function bar() {}\n};\n", "<?php\n$a = new class($a->{'b'}, ${'c'}) {\n    public $a;\n\n    public $b;\n\n    public function foo() {}\n\n    public function bar() {}\n};\n"},
		{"class in arguments", nil, "<?php\n$a = new class(new class {\n    public $q;\n    public $r;\n}) {\n    public $a;\n    public $b;\n    public function foo() {}\n    public function bar() {}\n};\n", "<?php\n$a = new class(new class {\n    public $q;\n\n    public $r;\n}) {\n\n    public $a;\n\n    public $b;\n\n    public function foo() {}\n\n    public function bar() {}\n};\n"},
		{"in a method", nil, "<?php\nclass A {\n    public $x;\n    public function foo() {\n        return new class(function () { return 1; }) {\n            public $a;\n            public $b;\n        };\n    }\n    public $y;\n    public function bar() {}\n}\n", "<?php\nclass A {\n    public $x;\n\n    public function foo() {\n        return new class(function () { return 1; }) {\n\n            public $a;\n\n            public $b;\n        };\n    }\n\n    public $y;\n\n    public function bar() {}\n}\n"},
		{"after a class", nil, "<?php\nclass A {\n    public $x;\n    public $y;\n}\n$a = new class(function () {}) {\n    public $a;\n    public $b;\n    public function foo() {}\n    public function bar() {}\n};\n", "<?php\nclass A {\n    public $x;\n\n    public $y;\n}\n$a = new class(function () {}) {\n    public $a;\n    public $b;\n    public function foo() {}\n    public function bar() {}\n};\n"},
		{"in a closure argument", nil, "<?php\n$a = new class(function () {\n    return new class(function () {}) {\n        public $q;\n        public $r;\n    };\n}) {\n    public $a;\n    public $b;\n    public function foo() {}\n    public function bar() {}\n};\n", "<?php\n$a = new class(function () {\n    return new class(function () {}) {\n\n        public $q;\n\n        public $r;\n    };\n}) {\n    public $a;\n    public $b;\n    public function foo() {}\n    public function bar() {}\n};\n"},
		{"in the body", nil, "<?php\n$a = new class(function () {}) {\n    public $a;\n    public function foo() {\n        return new class(function () {}) {\n            public $q;\n            public $r;\n        };\n    }\n    public function bar() {\n        return new class {\n            public $s;\n            public $t;\n        };\n    }\n};\n", "<?php\n$a = new class(function () {}) {\n    public $a;\n    public function foo() {\n        return new class(function () {}) {\n            public $q;\n            public $r;\n        };\n    }\n    public function bar() {\n        return new class {\n            public $s;\n\n            public $t;\n        };\n    }\n};\n"},
		{"in the arguments of a class in a method", nil, "<?php\nclass A {\n    public function foo() {\n        return new class(new class(function () {}) {\n            public $q;\n            public $r;\n        }) {\n            public $a;\n            public $b;\n        };\n    }\n}\n", "<?php\nclass A {\n    public function foo() {\n        return new class(new class(function () {}) {\n\n            public $q;\n\n            public $r;\n        }) {\n            public $a;\n            public $b;\n        };\n    }\n}\n"},
	})
}

func TestSingleTraitInsertPerStatementInPlace(t *testing.T) {
	t.Parallel()
	aliasRunUpstreamCases(t, SingleTraitInsertPerStatement{}, []aliasUpstreamCase{
		{"same line", nil, "<?php\nclass A {\n    use A, B;\n}\n", "<?php\nclass A {\n    use A;use B;\n}\n"},
		{"three", nil, "<?php\nclass A {\n    use A, B, C;\n}\n", "<?php\nclass A {\n    use A;use B;use C;\n}\n"},
		{"next line", nil, "<?php\nclass A {\n    use D,\n        E;\n}\n", "<?php\nclass A {\n    use D;\n    use E;\n}\n"},
		{"adaptations stay", nil, "<?php\nclass A {\n    use F, G { F::a insteadof G; }\n}\n", "<?php\nclass A {\n    use F, G { F::a insteadof G; }\n}\n"},
		{"spaces", nil, "<?php\nclass A {\n        use H ,  I ;\n}\n", "<?php\nclass A {\n        use H ;use I ;\n}\n"},
		{"comment", nil, "<?php\nclass A {\n    use J, /* c */ K;\n}\n", "<?php\nclass A {\n    use J; /* c */use K;\n}\n"},
		{"single", nil, "<?php\nclass A {\n    use L;\n}\n", "<?php\nclass A {\n    use L;\n}\n"},
		{"one line class", nil, "<?php\nclass B { use A, B; }\n", "<?php\nclass B { use A;use B; }\n"},
		{"no space", nil, "<?php\nclass C {\n\tuse A,B;\n}\n", "<?php\nclass C {\n\tuse A;use B;\n}\n"},
		{"qualified, mixed", nil, "<?php\nclass C {\n    use \\A\\B, C\\D,\n        E;\n}\n", "<?php\nclass C {\n    use \\A\\B;use C\\D;\n    use E;\n}\n"},
		{"comment before comma", nil, "<?php\nclass C {\n    use F // c\n        , G;\n}\n", "<?php\nclass C {\n    use F // c\n        ;use G;\n}\n"},
		{"blank line", nil, "<?php\nclass C {\n    use H,\n\n        I;\n}\n", "<?php\nclass C {\n    use H;\n    use I;\n}\n"},
		{"docblock before", nil, "<?php\nclass C {\n    /** d */ use J, K;\n}\n", "<?php\nclass C {\n    /** d */ use J;use K;\n}\n"},
		{"less indent on next line", nil, "<?php\nclass C {\n    use L,\n M;\n}\n", "<?php\nclass C {\n    use L;\n    use M;\n}\n"},
		{"trait and enum", nil, "<?php\ntrait T { use A, B; }\nenum E { use A,  B; }\n", "<?php\ntrait T { use A;use B; }\nenum E { use A;use B; }\n"},
		{"closure use stays", nil, "<?php\n$f = function () use ($a, $b) {};\n", "<?php\n$f = function () use ($a, $b) {};\n"},
		{"CRLF", nil, "<?php\r\nclass C {\r\n    use A,\r\n        B;\r\n    use C, D;\r\n}\r\n", "<?php\r\nclass C {\r\n    use A;\r\n    use B;\r\n    use C;use D;\r\n}\r\n"},
		{"anonymous class", nil, "<?php\n$a = new class {\n    use A, B;\n};\n", "<?php\n$a = new class {\n    use A;use B;\n};\n"},
	})
}

func TestLowerCaseKeywordConstantAndCaseNames(t *testing.T) {
	t.Parallel()
	aliasRunUpstreamCases(t, LowerCaseKeyword{}, []aliasUpstreamCase{
		{"typed constant", nil, "<?php\nfinal class ReactEvent\n{\n    public const string EXIT = 'exit';\n    const int DIE = 3;\n    public const ?string EVAL = null;\n    public const string DATA = self::EXIT;\n}\n", "<?php\nfinal class ReactEvent\n{\n    public const string EXIT = 'exit';\n    const int DIE = 3;\n    public const ?string EVAL = null;\n    public const string DATA = self::EXIT;\n}\n"},
		{"untyped constant", nil, "<?php\nclass A\n{\n    const EXIT = 1;\n    public const DIE = 2;\n}\n", "<?php\nclass A\n{\n    const EXIT = 1;\n    public const DIE = 2;\n}\n"},
		{"enum case", nil, "<?php\nenum E { case EXIT; case DIE; const X = self::EXIT; }\n", "<?php\nenum E { case EXIT; case DIE; const X = self::EXIT; }\n"},
		{"backed enum case", nil, "<?php\nenum E: int { case EXIT = 1; case DIE = 2; case Parent = 3; case SELF = 4; }\n", "<?php\nenum E: int { case EXIT = 1; case DIE = 2; case Parent = 3; case SELF = 4; }\n"},
		{"keywords", nil, "<?php\nclass A extends B { function f() { $c = EXIT; EVAL(\"1\"); DIE(1); new PARENT; SELF::f(); EXIT; } }\n", "<?php\nclass A extends B { function f() { $c = exit; eval(\"1\"); die(1); new parent; self::f(); exit; } }\n"},
	})
}
