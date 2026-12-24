package rules

import (
	"os"
	"path/filepath"
	"runtime"
	"strings"
	"testing"

	"github.com/ecsphp/ecs-src/blink/internal/fixer"
	"github.com/ecsphp/ecs-src/blink/internal/lexer"
	"github.com/ecsphp/ecs-src/blink/internal/tokens"
)

func errorLines(errs []fixer.CodingStandardError) []int {
	lines := make([]int, 0, len(errs))
	for _, e := range errs {
		lines = append(lines, e.Line)
	}
	return lines
}

// TestGenericLineLengthNeedsOpenTag: the sniff listens to T_OPEN_TAG, so a
// template without "<?php" is never checked.
func TestGenericLineLengthNeedsOpenTag(t *testing.T) {
	t.Parallel()
	long := strings.Repeat("a", 120)
	rule := GenericLineLength{LineLimit: 80, AbsoluteLineLimit: 100}
	for src, want := range map[string]int{
		"<div>" + long + "</div>\n":                0,
		"<?= $a ?>\n<div>" + long + "</div>\n":     0,
		"<div>" + long + "</div>\n<?php $a = 1;\n": 1,
		"<?php\n$a = '" + long + "';\n":            1,
	} {
		if errs := rule.Errors(tokens.New(lexer.Lex(src))); len(errs) != want {
			t.Errorf("%q: want %d errors, got %+v", src, want, errs)
		}
	}
}

// TestExecutableFileNeedsOpenTag: an executable file without a PHP open tag is
// not reported.
func TestExecutableFileNeedsOpenTag(t *testing.T) {
	t.Parallel()
	if runtime.GOOS == "windows" {
		t.Skip("Windows has no execute permission bits")
	}
	path := filepath.Join(t.TempDir(), "basic.php")
	if err := os.WriteFile(path, []byte("Hello World\n"), 0o600); err != nil {
		t.Fatal(err)
	}
	if err := os.Chmod(path, 0o755); err != nil {
		t.Fatal(err)
	}
	for src, want := range map[string]int{"": 0, "Hello World\n": 0, "<?= 'Hello World' ?>\n": 1} {
		s := tokens.New(lexer.Lex(src))
		s.SetPath(path)
		if errs := (ExecutableFile{}).Errors(s); len(errs) != want {
			t.Errorf("%q: want %d errors, got %+v", src, want, errs)
		}
	}
}

// TestInlineThenBeforeName: a "?" followed by a constant is a ternary unless a
// declaration precedes it.
func TestInlineThenBeforeName(t *testing.T) {
	t.Parallel()
	src := `<?php
class A
{
    const ?B C = null;
    public ?B $d;
    public static ?B $e;
    function f(?B $g, #[H] ?B $i): ?B
    {
        $j = fn (?B $k): ?B => $k;
        $l = $g ? B . 'm' : $g;
        return $l.($g ? DIRECTORY_SEPARATOR.$l : $l);
    }
    function n($o)
    {
        return static::p($o ? B.$o : $o);
    }
}
`
	got := errorLines(DisallowInlineIf{}.Errors(tokens.New(lexer.Lex(src))))
	want := []int{10, 11, 15}
	if len(got) != len(want) {
		t.Fatalf("want lines %v, got %v", want, got)
	}
	for i := range want {
		if got[i] != want[i] {
			t.Fatalf("want lines %v, got %v", want, got)
		}
	}
}
