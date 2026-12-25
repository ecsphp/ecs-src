package rules

import "testing"

// Cases of the fixes in PHP-CS-Fixer 3.95.28 - 3.95.33; every expected output is
// what PHP-CS-Fixer 3.95.33 produces for the input.

func TestSwitchContinueToBreakParenthesesInLoopCondition(t *testing.T) {
	t.Parallel()
	aliasRunUpstreamCases(t, SwitchContinueToBreak{}, []aliasUpstreamCase{
		{"nested for with parentheses in condition", nil, "<?php\nswitch ($a) {\n    case 1:\n        for ($i = 1; ($n + 1) > $i; ++$i) {\n            if ($b) {\n                continue;\n            }\n        }\n\n        continue;\n}\n", "<?php\nswitch ($a) {\n    case 1:\n        for ($i = 1; ($n + 1) > $i; ++$i) {\n            if ($b) {\n                continue;\n            }\n        }\n\n        break;\n}\n"},
	})
}

func TestUseArrowFunctionsPipeOperand(t *testing.T) {
	t.Parallel()
	aliasRunUpstreamCases(t, UseArrowFunctions{}, []aliasUpstreamCase{
		{"do not convert closure on the right-hand side of pipe operator", nil, "<?php\n$result = 5\n    |> function ($v) { return $v + 1; }\n    |> strval(...);\n", "<?php\n$result = 5\n    |> function ($v) { return $v + 1; }\n    |> strval(...);\n"},
		{"do not convert static closure on the right-hand side of pipe operator", nil, "<?php\n$result = $value |> static function (int $v): int { return $v * 2; };\n", "<?php\n$result = $value |> static function (int $v): int { return $v * 2; };\n"},
		{"do not convert closure with attribute on the right-hand side of pipe operator", nil, "<?php\n$result = $value |> #[Pure] static function (int $v): int { return $v * 2; };\n", "<?php\n$result = $value |> #[Pure] static function (int $v): int { return $v * 2; };\n"},
		{"do not convert closure on the left-hand side of pipe operator", nil, "<?php\n$double = static function (int $v): int { return $v * 2; } |> memoize(...);\n", "<?php\n$double = static function (int $v): int { return $v * 2; } |> memoize(...);\n"},
		{"convert parenthesized closure in pipe chain", nil, "<?php\n$result = 5 |> (function ($v) { return $v + 1; }) |> strval(...);\n", "<?php\n$result = 5 |> (fn ($v) => $v + 1) |> strval(...);\n"},
		{"convert closure used as argument in pipe chain", nil, "<?php\n$result = 5 |> wrap(function ($v) { return $v + 1; }) |> strval(...);\n", "<?php\n$result = 5 |> wrap(fn ($v) => $v + 1) |> strval(...);\n"},
	})
}

func TestNewWithParenthesesBeforeOperators(t *testing.T) {
	t.Parallel()
	aliasRunUpstreamCases(t, NewWithParentheses{}, []aliasUpstreamCase{
		{"concat", nil, "<?php $a = new X . \"foo\";", "<?php $a = new X() . \"foo\";"},
		{"coalesce", nil, "<?php $a = new X ?? $b;", "<?php $a = new X() ?? $b;"},
		{"match arm", nil, "<?php $a = match ($b) { 1 => new X, default => new Y };", "<?php $a = match ($b) { 1 => new X(), default => new Y() };"},
		{"concat, named_class off", map[string]any{"named_class": false}, "<?php $a = new X() . \"foo\";", "<?php $a = new X . \"foo\";"},
		{"coalesce, named_class off", map[string]any{"named_class": false}, "<?php $a = new X() ?? $b;", "<?php $a = new X ?? $b;"},
		{"match arm, named_class off", map[string]any{"named_class": false}, "<?php $a = match ($b) { 1 => new X(), default => new Y() };", "<?php $a = match ($b) { 1 => new X, default => new Y };"},
		{"whitespace stays, named_class off", map[string]any{"named_class": false}, "<?php $a = new X () . \"a\";", "<?php $a = new X  . \"a\";"},
		{"comment stays, named_class off", map[string]any{"named_class": false}, "<?php $a = new X/* c */() . \"a\";", "<?php $a = new X/* c */ . \"a\";"},
		{"dynamic class, named_class off", map[string]any{"named_class": false}, "<?php $a = new $b->c() . new self::$m[0]();", "<?php $a = new $b->c . new self::$m[0];"},
		{"method call keeps parentheses, named_class off", map[string]any{"named_class": false}, "<?php $a = new X()->foo() . new Y()?->bar;", "<?php $a = new X()->foo() . new Y()?->bar;"},
		{"arguments keep parentheses, named_class off", map[string]any{"named_class": false}, "<?php $a = new X(1) . new Y;", "<?php $a = new X(1) . new Y;"},
	})
}

func TestSingleSpaceAroundConstructCloneBeforeParenthesis(t *testing.T) {
	t.Parallel()
	aliasRunUpstreamCases(t, SingleSpaceAroundConstruct{}, []aliasUpstreamCase{
		{"clone(", map[string]any{"constructs_followed_by_a_single_space": []any{"clone"}}, "<?php clone($foo);", "<?php clone($foo);"},
		{"clone   (", map[string]any{"constructs_followed_by_a_single_space": []any{"clone"}}, "<?php clone   ($foo);", "<?php clone ($foo);"},
		{"clone with", map[string]any{"constructs_followed_by_a_single_space": []any{"clone"}}, "<?php $copy = clone($object, [\"name\" => \"new\"]);", "<?php $copy = clone($object, [\"name\" => \"new\"]);"},
	})
}

func TestStatementIndentationAfterOpenTagInBlock(t *testing.T) {
	t.Parallel()
	aliasRunUpstreamCases(t, StatementIndentation{}, []aliasUpstreamCase{
		{"comment right after open tag inside block", nil, "<?php if ($a) { ?>\n<?php\n// c\n$t = 1;\n?>\n<div></div>\n<?php } ?>\n", "<?php if ($a) { ?>\n<?php\n    // c\n    $t = 1;\n    ?>\n<div></div>\n<?php } ?>\n"},
		{"statement right after open tag inside block", nil, "<?php if ($a) { ?>\n<?php\n$t = 1;\n$u = 2;\n?>\n<div></div>\n<?php } ?>\n", "<?php if ($a) { ?>\n<?php\n    $t = 1;\n    $u = 2;\n    ?>\n<div></div>\n<?php } ?>\n"},
		{"doc comment right after open tag inside block", nil, "<?php if ($a) { ?>\n<?php\n/** c */\n$t = 1;\n?>\n<?php } ?>\n", "<?php if ($a) { ?>\n<?php\n    /** c */\n    $t = 1;\n    ?>\n<?php } ?>\n"},
		{"multiline comment right after open tag inside block", nil, "<?php if ($a) { ?>\n<?php\n/*\n * c\n */\n$t = 1;\n?>\n<?php } ?>\n", "<?php if ($a) { ?>\n<?php\n    /*\n * c\n */\n    $t = 1;\n    ?>\n<?php } ?>\n"},
		{"blank line after open tag inside block", nil, "<?php if ($a) { ?>\n<?php\n\n// c\n$t = 1;\n?>\n<?php } ?>\n", "<?php if ($a) { ?>\n<?php\n\n    // c\n    $t = 1;\n    ?>\n<?php } ?>\n"},
		{"control structure right after open tag inside block", nil, "<?php if ($a) { ?>\n<?php\nforeach ($a as $b) {\necho 2;\n}\n?>\n<?php } ?>\n", "<?php if ($a) { ?>\n<?php\nforeach ($a as $b) {\n    echo 2;\n}\n    ?>\n<?php } ?>\n"},
		{"comment right after open tag inside alternative syntax", nil, "<?php if ($a) : ?>\n<?php\n// c\n$t = 1;\n?>\n<div></div>\n<?php endif; ?>\n", "<?php if ($a) : ?>\n<?php\n    // c\n    $t = 1;\n    ?>\n<div></div>\n<?php endif; ?>\n"},
		{"html before open tag inside block", nil, "<?php foreach ($a as $b) { ?>\n  <?php\n  // c\n  $t = 1;\n  ?>\n<?php } ?>\n", "<?php foreach ($a as $b) { ?>\n  <?php\n  // c\n  $t = 1;\n    ?>\n<?php } ?>\n"},
	})
}

func TestSimplifiedIfReturnAfterElseifChain(t *testing.T) {
	t.Parallel()
	aliasRunUpstreamCases(t, SimplifiedIfReturn{}, []aliasUpstreamCase{
		{"else-if after a branch that does not return", nil, "<?php if ($bar) { $baz = 1; } else if ($foo) { return true; } return false;", "<?php if ($bar) { $baz = 1; } else if ($foo) { return true; } return false;"},
		{"else-if-braceless after a branch that does not return", nil, "<?php if ($bar) $baz = 1; else if ($foo) return false; return true;", "<?php if ($bar) $baz = 1; else if ($foo) return false; return true;"},
		{"elseif after a branch that does not return", nil, "<?php if ($bar) { $baz = 1; } elseif ($foo) { return true; } return false;", "<?php if ($bar) { $baz = 1; } elseif ($foo) { return true; } return false;"},
		{"elseif-braceless after a branch that does not return", nil, "<?php if ($bar) $baz = 1; elseif ($foo) return false; return true;", "<?php if ($bar) $baz = 1; elseif ($foo) return false; return true;"},
		{"elseif after an elseif that does not return", nil, "<?php if ($bar) { return $bar; } elseif ($baz) { $baz = 1; } elseif ($foo) { return true; } return false;", "<?php if ($bar) { return $bar; } elseif ($baz) { $baz = 1; } elseif ($foo) { return true; } return false;"},
		{"elseif after branches that end with throw and return", nil, "<?php if ($bar) { throw new Exception(); } elseif ($baz) { return $baz; } elseif ($foo) { return true; } return false;", "<?php if ($bar) { throw new Exception(); } elseif ($baz) { return $baz; } return (bool) ($foo);"},
		{"elseif after a branch that ends with exit", nil, "<?php if ($a) { exit; } elseif ($foo) { return true; } return false;", "<?php if ($a) { exit; } return (bool) ($foo);"},
		{"elseif after a braceless throw", nil, "<?php if ($a) return 1; elseif ($b) throw new X(); elseif ($foo) return true; return false;", "<?php if ($a) return 1; elseif ($b) throw new X(); elseif ($foo) return true; return false;"},
		{"elseif after a branch with a nested return", nil, "<?php if ($a) { if ($b) { return 1; } } elseif ($foo) { return true; } return false;", "<?php if ($a) { if ($b) { return 1; } } elseif ($foo) { return true; } return false;"},
	})
}

func TestNumericLiteralSeparatorExponent(t *testing.T) {
	t.Parallel()
	aliasRunUpstreamCases(t, NumericLiteralSeparator{}, []aliasUpstreamCase{
		{"01234567e10", nil, "<?php echo 01234567e10;", "<?php echo 01_234_567e10;"},
		{"0123E5", nil, "<?php echo 0123E5;", "<?php echo 0_123E5;"},
		{"01e-12345", nil, "<?php echo 01e-12345;", "<?php echo 01e-12_345;"},
		{"1.5E+3", nil, "<?php echo 1.5E+3;", "<?php echo 1.5E+3;"},
		{".5e+5", nil, "<?php echo .5e+5;", "<?php echo .5e+5;"},
		{"1e+12345", nil, "<?php echo 1e+12345;", "<?php echo 1e+12_345;"},
		{"1e+123456", nil, "<?php echo 1e+123456;", "<?php echo 1e+123_456;"},
		{"1234.5678e+1234", nil, "<?php echo 1234.5678e+1234;", "<?php echo 1_234.567_8e+1_234;"},
	})
}

func TestSwitchCaseSpaceWithFineDefault(t *testing.T) {
	t.Parallel()
	aliasRunUpstreamCases(t, SwitchCaseSpace{}, []aliasUpstreamCase{
		{"default case is fine", nil, "<?php\n                switch ($a) {\n                    case \"prod\" :\n                    case \"stg\"   :\n                    case \"dev\":\n                    case \"test\"    :\n                    default:\n                }\n", "<?php\n                switch ($a) {\n                    case \"prod\":\n                    case \"stg\":\n                    case \"dev\":\n                    case \"test\":\n                    default:\n                }\n"},
	})
}

func TestSingleImportPerStatementAnonymousClassWithClosureArgument(t *testing.T) {
	t.Parallel()
	aliasRunUpstreamCases(t, SingleImportPerStatement{}, []aliasUpstreamCase{
		{"closure argument", nil, "<?php $foo = new class(function () use ($a, $b): void {}) {};", "<?php $foo = new class(function () use ($a, $b): void {}) {};"},
		{"trait use", nil, "<?php\n\n$foo = new class(function () use ($a, $b): void {}) {\n    use Bar, Baz;\n};\n", "<?php\n\n$foo = new class(function () use ($a, $b): void {}) {\n    use Bar, Baz;\n};\n"},
		{"trait use and imports", nil, "<?php\nuse A\\B, A\\C;\n$foo = new class(function () use ($a, $b): void {}) {\n    use Bar, Baz;\n    public function x() { return function () use ($c, $d) {}; }\n};\n", "<?php\nuse A\\B;\nuse A\\C;\n$foo = new class(function () use ($a, $b): void {}) {\n    use Bar, Baz;\n    public function x() { return function () use ($c, $d) {}; }\n};\n"},
	})
}

func TestNoUnusedImportsAnonymousClassWithClosureArgument(t *testing.T) {
	t.Parallel()
	aliasRunUpstreamCases(t, NoUnusedImports{}, []aliasUpstreamCase{
		{"trait use", nil, "<?php\n\n$foo = new class(function () use ($a, $b): void {}) {\n    use Bar, Baz;\n};\n", "<?php\n\n$foo = new class(function () use ($a, $b): void {}) {\n    use Bar, Baz;\n};\n"},
		{"trait use and imports", nil, "<?php\nuse A\\B, A\\C;\n$foo = new class(function () use ($a, $b): void {}) {\n    use Bar, Baz;\n    public function x() { return function () use ($c, $d) {}; }\n};\n", "<?php\n$foo = new class(function () use ($a, $b): void {}) {\n    use Bar, Baz;\n    public function x() { return function () use ($c, $d) {}; }\n};\n"},
	})
}

func TestSingleLineAfterImportsAnonymousClassWithClosureArgument(t *testing.T) {
	t.Parallel()
	aliasRunUpstreamCases(t, SingleLineAfterImports{}, []aliasUpstreamCase{
		{"trait use", nil, "<?php\n\n$foo = new class(function () use ($a, $b): void {}) {\n    use Bar, Baz;\n};\n", "<?php\n\n$foo = new class(function () use ($a, $b): void {}) {\n    use Bar, Baz;\n};\n"},
		{"trait use and imports", nil, "<?php\nuse A\\B, A\\C;\n$foo = new class(function () use ($a, $b): void {}) {\n    use Bar, Baz;\n    public function x() { return function () use ($c, $d) {}; }\n};\n", "<?php\nuse A\\B, A\\C;\n\n$foo = new class(function () use ($a, $b): void {}) {\n    use Bar, Baz;\n    public function x() { return function () use ($c, $d) {}; }\n};\n"},
	})
}

func TestFullyQualifiedStrictTypesSeeFunctionAndReservedName(t *testing.T) {
	t.Parallel()
	aliasRunUpstreamCases(t, FullyQualifiedStrictTypes{}, []aliasUpstreamCase{
		{"ignore @see with function reference", nil, "<?php\n\nuse Foo\\Bar;\n\n/**\n * @see bar()\n * {@see bar()}\n * @see \\Foo\\Bar()\n */\nfunction baz(Bar $bar): void {}", "<?php\n\nuse Foo\\Bar;\n\n/**\n * @see bar()\n * {@see bar()}\n * @see \\Foo\\Bar()\n */\nfunction baz(Bar $bar): void {}"},
		{"@see with class and method reference", nil, "<?php\n\nuse Foo\\Bar;\n\n/**\n * @see \\Foo\\Bar\n * @see \\Foo\\Bar::baz()\n */\nfunction baz(Bar $bar): void {}\n", "<?php\n\nuse Foo\\Bar;\n\n/**\n * @see Bar\n * @see Bar::baz()\n */\nfunction baz(Bar $bar): void {}\n"},
		{"do not import if short name is reserved type", map[string]any{"import_symbols": true}, "<?php\n\nnamespace Ns;\n\nclass Resource\n{\n    public \\Ns2\\Resource $resource;\n    public \\Ns2\\City $city;\n}\n", "<?php\n\nnamespace Ns;\nuse Ns2\\City;\n\nclass Resource\n{\n    public \\Ns2\\Resource $resource;\n    public City $city;\n}\n"},
		{"do not import reserved short names", map[string]any{"import_symbols": true}, "<?php\n\nnamespace Ns;\n\nfunction f(\\Ns2\\String $a, \\Ns2\\Mixed $b, \\Ns2\\Sub\\Int $c, \\Ns2\\Sub\\Foo $d): \\Ns2\\Void {}\n", "<?php\n\nnamespace Ns;\nuse Ns2\\Sub\\Foo;\n\nfunction f(\\Ns2\\String $a, \\Ns2\\Mixed $b, \\Ns2\\Sub\\Int $c, Foo $d): \\Ns2\\Void {}\n"},
	})
}
