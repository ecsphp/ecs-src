package rules

import (
	"testing"

	"github.com/ecsphp/ecs-src/blink/internal/fixer"
	"github.com/ecsphp/ecs-src/blink/internal/lexer"
	"github.com/ecsphp/ecs-src/blink/internal/tokens"
)

func TestStandaloneLinePlainConstructorParam(t *testing.T) {
	t.Parallel()
	f := StandaloneLinePlainConstructorParam{}

	// 4+ plain params: each on its own line
	got, changed := apply(t, f, "<?php\nclass A\n{\n    public function __construct($a, $b, $c, $d)\n    {\n    }\n}\n")
	if want := "<?php\nclass A\n{\n    public function __construct(\n        $a,\n        $b,\n        $c,\n        $d\n    )\n    {\n    }\n}\n"; !changed || got != want {
		t.Fatalf("four: changed=%v got=%q", changed, got)
	}

	// typed params also break
	got, changed = apply(t, f, "<?php\nclass A\n{\n    public function __construct(int $a, string $b, Foo $c, Bar $d)\n    {\n    }\n}\n")
	if want := "<?php\nclass A\n{\n    public function __construct(\n        int $a,\n        string $b,\n        Foo $c,\n        Bar $d\n    )\n    {\n    }\n}\n"; !changed || got != want {
		t.Fatalf("typed: changed=%v got=%q", changed, got)
	}

	// 3 params stay inline
	if _, changed := apply(t, f, "<?php\nclass A\n{\n    public function __construct($a, $b, $c)\n    {\n    }\n}\n"); changed {
		t.Fatal("fewer than 4 params must stay inline")
	}

	// promoted constructor is left to StandaloneLinePromotedProperty
	if _, changed := apply(t, f, "<?php\nclass A\n{\n    public function __construct($a, $b, $c, private int $d)\n    {\n    }\n}\n"); changed {
		t.Fatal("promoted constructor must be skipped")
	}
}

// priority 40 runs it before MethodArgumentSpace, which then puts each
// parameter attribute on its own line, as ECS does
func TestStandaloneLinePlainConstructorParamRunsBeforeMethodArgumentSpace(t *testing.T) {
	t.Parallel()
	fixers := []fixer.Fixer{MethodArgumentSpace{}, StandaloneLinePlainConstructorParam{}}
	CanonicalOrder(fixers)
	s := tokens.New(lexer.Lex("<?php\nclass A\n{\n    public function __construct(#[\\SensitiveParameter] string $a, $b, $c, $d)\n    {\n    }\n}\n"))
	for _, f := range fixers {
		f.Fix(s)
	}
	want := "<?php\nclass A\n{\n    public function __construct(\n        #[\\SensitiveParameter]\n        string $a,\n        $b,\n        $c,\n        $d\n    )\n    {\n    }\n}\n"
	if got := s.Render(); got != want {
		t.Fatalf("got %q", got)
	}
}
