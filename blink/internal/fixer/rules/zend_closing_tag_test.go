package rules

import (
	"testing"

	"github.com/ecsphp/ecs-src/blink/internal/lexer"
	"github.com/ecsphp/ecs-src/blink/internal/tokens"
)

// The whitespace around a removed "?>" is one token, so the file ends with one line break.
func TestZendClosingTagThenSingleBlankLineAtEof(t *testing.T) {
	t.Parallel()
	for _, src := range []string{
		"<?php\nfoo();\n?>\n\n\n",
		"<?php\nfoo();\n?>",
		"<?php\nfoo() ?>\n",
	} {
		s := tokens.New(lexer.Lex(src))
		ZendClosingTag{}.Fix(s)
		SingleBlankLineAtEndOfFile{}.Fix(s)
		if got, want := s.Render(), "<?php\nfoo();\n"; got != want {
			t.Errorf("%q: got %q, want %q", src, got, want)
		}
	}
}
