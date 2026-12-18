package rules

import (
	"testing"

	"github.com/ecsphp/ecs-src/blink/internal/fixer"
)

// TestDoubleAsteriskInlineVar promotes a single-asterisk inline /* @var */ to a docblock.
func TestDoubleAsteriskInlineVar(t *testing.T) {
	t.Parallel()
	got, changed := apply(t, DoubleAsteriskInlineVar{}, "<?php\nfunction f() {\n    /* @var int $x */\n    return $x;\n}\n")
	if want := "<?php\nfunction f() {\n    /** @var int $x */\n    return $x;\n}\n"; !changed || got != want {
		t.Fatalf("changed=%v got=%q want=%q", changed, got, want)
	}
	idempotent(t, DoubleAsteriskInlineVar{}, got)

	if _, changed := apply(t, DoubleAsteriskInlineVar{}, "<?php\n/** @var int $x */\n$x = 1;\n"); changed {
		t.Fatal("already-double-asterisk must not change")
	}
}

// TestFixTagTypo rewrites a plural @returns tag to @return.
func TestFixTagTypo(t *testing.T) {
	t.Parallel()
	got, changed := apply(t, FixTagTypo{}, "<?php\nclass A {\n    /**\n     * @returns int\n     */\n    function f() {}\n}\n")
	if want := "<?php\nclass A {\n    /**\n     * @return int\n     */\n    function f() {}\n}\n"; !changed || got != want {
		t.Fatalf("changed=%v got=%q want=%q", changed, got, want)
	}
	idempotent(t, FixTagTypo{}, got)
}

// TestTypeToVarTag rewrites a @type property tag to @var.
func TestTypeToVarTag(t *testing.T) {
	t.Parallel()
	got, changed := apply(t, TypeToVarTag{}, "<?php\nclass A {\n    /** @type int */\n    public $x;\n}\n")
	if want := "<?php\nclass A {\n    /** @var int */\n    public $x;\n}\n"; !changed || got != want {
		t.Fatalf("changed=%v got=%q want=%q", changed, got, want)
	}
	idempotent(t, TypeToVarTag{}, got)
}

// TestTypeToVarTagSkipsDescription leaves "@type" inside a description untouched,
// only rewriting it at the start of a doc line (mirrors #81).
func TestTypeToVarTagSkipsDescription(t *testing.T) {
	t.Parallel()
	src := "<?php\nclass A {\n    /**\n     * Matches only \"@type\" at the start of a line\n     */\n    public $x;\n}\n"
	if got, changed := apply(t, TypeToVarTag{}, src); changed || got != src {
		t.Fatalf("@type in a description must not change: %q", got)
	}
}

// TestMergeDocBlockStart folds an empty leading line into the /** opener.
func TestMergeDocBlockStart(t *testing.T) {
	t.Parallel()
	got, changed := apply(t, MergeDocBlockStart{}, "<?php\nclass A {\n    /*\n     *\n     * @var int\n     */\n    private $x;\n}\n")
	if want := "<?php\nclass A {\n    /**\n     * @var int\n     */\n    private $x;\n}\n"; !changed || got != want {
		t.Fatalf("changed=%v got=%q want=%q", changed, got, want)
	}
	idempotent(t, MergeDocBlockStart{}, got)
}

// TestAddMissingVarName appends the variable name to a bare @var docblock.
func TestAddMissingVarName(t *testing.T) {
	t.Parallel()
	got, changed := apply(t, AddMissingVarName{}, "<?php\nfunction f() {\n    /** @var int */\n    $x = 1;\n    return $x;\n}\n")
	if want := "<?php\nfunction f() {\n    /** @var int $x */\n    $x = 1;\n    return $x;\n}\n"; !changed || got != want {
		t.Fatalf("changed=%v got=%q want=%q", changed, got, want)
	}
	idempotent(t, AddMissingVarName{}, got)
}

// TestSingleLineInlineVarDocBlock collapses a multi-line inline @var to one line.
func TestSingleLineInlineVarDocBlock(t *testing.T) {
	t.Parallel()
	got, changed := apply(t, SingleLineInlineVarDocBlock{}, "<?php\nfunction f() {\n    /**\n     * @var int\n     */\n    $x = 1;\n    return $x;\n}\n")
	if want := "<?php\nfunction f() {\n    /** @var int */\n    $x = 1;\n    return $x;\n}\n"; !changed || got != want {
		t.Fatalf("changed=%v got=%q want=%q", changed, got, want)
	}
	idempotent(t, SingleLineInlineVarDocBlock{}, got)
}

// TestRemoveSuperfluousReturnName drops the variable name after a @return type.
func TestRemoveSuperfluousReturnName(t *testing.T) {
	t.Parallel()
	got, changed := apply(t, RemoveSuperfluousReturnName{}, "<?php\nclass A {\n    /**\n     * @return int $result\n     */\n    function f() {}\n}\n")
	if want := "<?php\nclass A {\n    /**\n     * @return int\n     */\n    function f() {}\n}\n"; !changed || got != want {
		t.Fatalf("changed=%v got=%q want=%q", changed, got, want)
	}
	idempotent(t, RemoveSuperfluousReturnName{}, got)

	// a PHPStan conditional return type is left alone; the variable is the condition, not a name
	for _, cond := range []string{
		"<?php\nclass A {\n    /**\n     * @return ($arrayHydration is true ? array<int, mixed> : array<int, LeadList>)\n     */\n    function f(bool $arrayHydration) {}\n}\n",
		"<?php\nclass A {\n    /**\n     * @return $arrayHydration ? array<int, mixed> : array<int, LeadList>\n     */\n    function f(bool $arrayHydration) {}\n}\n",
	} {
		if got, changed := apply(t, RemoveSuperfluousReturnName{}, cond); changed || got != cond {
			t.Fatalf("conditional return type changed=%v got=%q", changed, got)
		}
	}
}

// TestRemoveSuperfluousVarName drops the variable name from a property @var.
func TestRemoveSuperfluousVarName(t *testing.T) {
	t.Parallel()
	got, changed := apply(t, RemoveSuperfluousVarName{}, "<?php\nclass A {\n    /**\n     * @var int $count\n     */\n    private $count;\n}\n")
	if want := "<?php\nclass A {\n    /**\n     * @var int\n     */\n    private $count;\n}\n"; !changed || got != want {
		t.Fatalf("changed=%v got=%q want=%q", changed, got, want)
	}
	idempotent(t, RemoveSuperfluousVarName{}, got)
}

// TestFixParamNameTypo corrects a @param name to match the real argument.
func TestFixParamNameTypo(t *testing.T) {
	t.Parallel()
	got, changed := apply(t, FixParamNameTypo{}, "<?php\nclass A {\n    /**\n     * @param int $bar\n     */\n    function f($foo) {}\n}\n")
	if want := "<?php\nclass A {\n    /**\n     * @param int $foo\n     */\n    function f($foo) {}\n}\n"; !changed || got != want {
		t.Fatalf("changed=%v got=%q want=%q", changed, got, want)
	}
	idempotent(t, FixParamNameTypo{}, got)

	// a @param inside a // line comment is not a real annotation and is left alone
	src := "<?php\nclass A {\n    // e.g. \"@param $a Can be used\"\n    function isKnownType($type) {}\n}\n"
	if got, changed := apply(t, FixParamNameTypo{}, src); changed || got != src {
		t.Fatalf("line-comment @param must be left alone: changed=%v got=%q", changed, got)
	}

	// $this in a generic type is not the param name
	src = "<?php\nclass A {\n    /**\n     * @param Builder<$this>  $query\n     */\n    function f($query, $kind) {}\n}\n"
	if got, changed := apply(t, FixParamNameTypo{}, src); changed || got != src {
		t.Fatalf("$this type must be left alone: changed=%v got=%q", changed, got)
	}

	got, changed = apply(t, FixParamNameTypo{}, "<?php\nclass A {\n    /**\n     * @param Builder<$this> $qurey\n     */\n    function f($query) {}\n}\n")
	if want := "<?php\nclass A {\n    /**\n     * @param Builder<$this> $query\n     */\n    function f($query) {}\n}\n"; !changed || got != want {
		t.Fatalf("changed=%v got=%q want=%q", changed, got, want)
	}
}

// TestSymplifyDocBlockSourceURLs verifies each SourceURL matches SourceURLFor(Name()).
func TestSymplifyDocBlockSourceURLs(t *testing.T) {
	t.Parallel()
	fixers := []fixer.Fixer{
		DoubleAsteriskInlineVar{}, FixTagTypo{}, TypeToVarTag{}, MergeDocBlockStart{},
		AddMissingVarName{}, SingleLineInlineVarDocBlock{}, RemoveSuperfluousReturnName{},
		RemoveSuperfluousVarName{}, RemoveParamDescriptionDuplicateName{}, FixParamNameTypo{},
	}
	for _, f := range fixers {
		if got, want := f.SourceURL(), fixer.SourceURLFor(f.Name()); got != want {
			t.Errorf("%s: SourceURL %q != SourceURLFor %q", f.Name(), got, want)
		}
	}
}

// TestRemoveMethodNameDuplicateDescriptionSSuffix removes descriptions whose first word
// genuinely ends with "s", e.g. "has" on has() (mirrors ecsphp/ecs#341).
func TestRemoveMethodNameDuplicateDescriptionSSuffix(t *testing.T) {
	t.Parallel()
	for _, tc := range []struct{ desc, method string }{
		{"has", "has"},
		{"Is alive", "isAlive"},
		{"fetchStats", "fetchStats"},
		{"Contacts a user", "contactUser"},
	} {
		src := "<?php\nclass A {\n    /**\n     * " + tc.desc + "\n     */\n    function " + tc.method + "() {}\n}\n"
		got, changed := apply(t, RemoveMethodNameDuplicateDescription{}, src)
		if want := "<?php\nclass A {\n    /**\n     */\n    function " + tc.method + "() {}\n}\n"; !changed || got != want {
			t.Fatalf("%s: changed=%v got=%q want=%q", tc.desc, changed, got, want)
		}
	}
}
