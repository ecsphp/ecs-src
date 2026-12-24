package rules

import (
	"strings"
	"testing"

	"github.com/ecsphp/ecs-src/blink/internal/fixer"
	"github.com/ecsphp/ecs-src/blink/internal/lexer"
	"github.com/ecsphp/ecs-src/blink/internal/tokens"
)

// reportedLines lists the lines the sniff reports in src.
func reportedLines(r fixer.ErrorReporter, src string) []int {
	lines := []int{}
	for _, e := range r.Errors(tokens.New(lexer.Lex(src))) {
		lines = append(lines, e.Line)
	}
	return lines
}

func assertReportedLines(t *testing.T, r fixer.ErrorReporter, src string, want ...int) {
	t.Helper()
	got := reportedLines(r, src)
	if len(got) != len(want) {
		t.Fatalf("got lines %v, want %v", got, want)
	}
	for i := range got {
		if got[i] != want[i] {
			t.Fatalf("got lines %v, want %v", got, want)
		}
	}
}

// TestDisallowInlineIfNullableReturnType: the "?" that starts a return type is
// T_NULLABLE, also before "static".
func TestDisallowInlineIfNullableReturnType(t *testing.T) {
	t.Parallel()
	src := "<?php\nclass A\n{\n    public static function b(): ?static\n    {\n        return $c ? null === $d : $e;\n    }\n}\n" +
		"$f = function () use ($g): ?static {};\n"
	assertReportedLines(t, DisallowInlineIf{}, src, 6)
}

// TestDisallowYodaConditionsMemberConstants: "null" behind "::" or "->" is a
// T_STRING, so no value is on the left.
func TestDisallowYodaConditionsMemberConstants(t *testing.T) {
	t.Parallel()
	src := "<?php\nA::NULL === $a;\n$a->null === $b;\n$a?->true === $b;\nnull === $a;\n"
	assertReportedLines(t, DisallowYodaConditions{}, src, 5)
}

// TestUnusedFunctionParameterNestedArrowFunctions: the ":" of a nested arrow
// function's return type does not end the outer one.
func TestUnusedFunctionParameterNestedArrowFunctions(t *testing.T) {
	t.Parallel()
	src := "<?php\n$a = fn ($b, $c): \\Closure => static fn ($d, $e): string => $b.$c.$d.$e;\n" +
		"$f = fn ($g, $h) => fn ($i): int => $i;\n"
	assertReportedLines(t, UnusedFunctionParameter{}, src, 3, 3)
}

// TestCommentedOutCodeTokenizerNames: "null" before "->" is a T_STRING and
// "parent:" a T_GOTO_LABEL, neither counts as code.
func TestCommentedOutCodeTokenizerNames(t *testing.T) {
	t.Parallel()
	src := "<?php\n// first get(): queueEmptiedAt === null -> parent::get(), sets queueEmptiedAt\n$a = 1;\n" +
		"// \"Hello\" (5 chars) centered in 30-col parent: offset = floor((30-5)/2) = 12\n$a = 2;\n" +
		"// $a = $b ? parent: null;\n"
	assertReportedLines(t, CommentedOutCode{}, src, 6)
}

// TestGenericLineLengthEchoTagOnly: "<?=" is no T_OPEN_TAG, so a template
// with only echo tags is never checked.
func TestGenericLineLengthEchoTagOnly(t *testing.T) {
	t.Parallel()
	long := "<p>" + strings.Repeat("a", 120) + "</p>\n"
	sniff := GenericLineLength{LineLimit: 80, AbsoluteLineLimit: 100}
	assertReportedLines(t, sniff, long+"<?= $a ?>\n")
	assertReportedLines(t, sniff, long+"<?php $a;\n", 1)
}

// TestDisallowBooleanStatementWithinConstruct: the parentheses of exit, eval
// and the like have an owner, as those of a condition do.
func TestDisallowBooleanStatementWithinConstruct(t *testing.T) {
	t.Parallel()
	src := "<?php\nexit($a > 0 || $b > 0 ? 1 : 0);\ndie($a && $b);\n$c = empty($a && $b);\n$c = array($a && $b);\n" +
		"$c = isset($a[$b && $c]);\neval($a && $b);\nunset($a[$b || $c]);\n$c = [$a && $b];\n$c = foo($a && $b);\n"
	assertReportedLines(t, DisallowBooleanStatement{}, src, 9, 10)
}
