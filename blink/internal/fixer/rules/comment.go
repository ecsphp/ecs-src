package rules

import (
	"strings"

	"github.com/ecsphp/ecs-src/blink/internal/token"
	"github.com/ecsphp/ecs-src/blink/internal/tokens"
)

// PHP-CS-Fixer: https://github.com/PHP-CS-Fixer/PHP-CS-Fixer/blob/master/src/Fixer/Comment/NoTrailingWhitespaceInCommentFixer.php
//
// NoTrailingWhitespaceInComment trims trailing spaces and tabs from each line of
// a comment or doc comment.
type NoTrailingWhitespaceInComment struct{}

func (NoTrailingWhitespaceInComment) Name() string {
	return `PhpCsFixer\Fixer\Comment\NoTrailingWhitespaceInCommentFixer`
}

func (NoTrailingWhitespaceInComment) SourceURL() string {
	return "https://github.com/PHP-CS-Fixer/PHP-CS-Fixer/blob/master/src/Fixer/Comment/NoTrailingWhitespaceInCommentFixer.php"
}

func (NoTrailingWhitespaceInComment) Fix(s *tokens.Stream) bool {
	changed := false
	for i := 0; i < s.Len(); i++ {
		t := s.At(i)
		if t.Kind != token.Comment && t.Kind != token.DocComment {
			continue
		}
		// "#[...]" attributes are captured as comment tokens but are real code in
		// PHP (and may hold heredoc bodies); this fixer must not touch them
		if strings.HasPrefix(t.Value, "#[") {
			continue
		}
		// the space before a "?>" that ends a line comment
		if t.Kind == token.Comment && !strings.HasPrefix(t.Value, "/*") &&
			i+1 < s.Len() && s.At(i+1).Kind == token.Whitespace {
			next := s.At(i + 1).Value
			switch rest := strings.TrimLeft(next, " \t"); {
			case rest == "":
				s.RemoveAt(i + 1)
				changed = true
			case rest != next:
				s.SetValue(i+1, rest)
				changed = true
			}
		}
		lines := strings.Split(t.Value, "\n")
		touched := false
		for k, line := range lines {
			trimmed := strings.TrimRight(line, " \t")
			if trimmed != line {
				lines[k] = trimmed
				touched = true
			}
		}
		if touched {
			s.SetValue(i, strings.Join(lines, "\n"))
			changed = true
		}
	}
	return changed
}
