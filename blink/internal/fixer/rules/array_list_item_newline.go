package rules

import (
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
		switch phpContent(s.At(i)) {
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

// phpContent is the content PHP gives t: the quotes of a string are tokens of
// their own.
func phpContent(t token.Token) string {
	v := t.Value
	if t.Kind != token.String || v == "" {
		return v
	}
	quote := func(c byte) bool { return c == '"' || c == '`' }
	switch {
	case t.Part == token.Head && quote(v[0]):
		return v[1:]
	case t.Part == token.Tail && quote(v[len(v)-1]):
		return v[:len(v)-1]
	}
	return v
}
