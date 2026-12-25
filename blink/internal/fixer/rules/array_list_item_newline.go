package rules

import (
	"strings"

	"github.com/ecsphp/ecs-src/blink/internal/token"
	"github.com/ecsphp/ecs-src/blink/internal/tokens"
)

// Symplify: https://github.com/symplify/coding-standard/blob/main/src/Fixer/ArrayNotation/ArrayListItemNewlineFixer.php
//
// ArrayListItemNewline breaks the line after each comma of an array with keys.
// Like Symplify, the arrays are found once: the line breaks put in a nested
// array do not move the end of the array around it.
type ArrayListItemNewline struct{}

func (ArrayListItemNewline) Name() string {
	return `Symplify\CodingStandard\Fixer\ArrayNotation\ArrayListItemNewlineFixer`
}

func (ArrayListItemNewline) SourceURL() string {
	return "https://github.com/symplify/coding-standard/blob/main/src/Fixer/ArrayNotation/ArrayListItemNewlineFixer.php"
}

func (ArrayListItemNewline) Fix(s *tokens.Stream) bool {
	changed := false
	for _, b := range arrayBlocks(s) {
		if isIndexedList(s, b.start, b.end) && breakAfterArrayCommas(s, b.start, b.end) {
			changed = true
		}
	}
	return changed
}

// breakAfterArrayCommas is Symplify's ArrayItemNewliner::fixArrayOpener().
func breakAfterArrayCommas(s *tokens.Stream, start, end int) bool {
	changed := false
	depth := 0
	for i := min(end, s.Len()) - 1; i > start; i-- {
		if s.Kind(i) == token.String {
			depth += stringDepth(s.At(i))
			continue
		}
		switch s.At(i).Value {
		case ")", "]", "}":
			depth++
			continue
		case "(", "[", "{":
			depth--
			continue
		case ",":
		default:
			continue
		}
		if depth != 0 {
			continue
		}
		next := i + 1
		if next >= s.Len() || hasLineFeed(s, next) {
			continue
		}
		ahead := next
		for ahead < s.Len() && s.Kind(ahead) == token.Whitespace && !hasNewline(s.At(ahead).Value) {
			ahead++
		}
		if (ahead < s.Len() && s.Kind(ahead) == token.Comment) || s.At(next).Value == "{" {
			continue
		}
		if ensureWhitespace(s, next, 0, "\n") {
			changed = true
		}
	}
	return changed
}

// stringDepth is the closers less the openers among the tokens PHP makes of a
// string part: its quotes, the "{" and "}" around code and the text between
// are apart.
func stringDepth(t token.Token) int {
	v := t.Value
	quote := func(c byte) bool { return c == '"' || c == '`' }
	if t.Part == token.Head && v != "" && quote(v[0]) {
		v = v[1:]
	}
	if t.Part == token.Tail && v != "" && quote(v[len(v)-1]) {
		v = v[:len(v)-1]
	}
	depth := 0
	if (t.Part == token.Mid || t.Part == token.Tail) && strings.HasPrefix(v, "}") {
		depth++
		v = v[1:]
	}
	if (t.Part == token.Head || t.Part == token.Mid) && strings.HasSuffix(v, "{") && !strings.HasSuffix(v, "${") {
		depth--
		v = v[:len(v)-1]
	}
	switch v {
	case ")", "]", "}":
		depth++
	case "(", "[", "{":
		depth--
	}
	return depth
}
