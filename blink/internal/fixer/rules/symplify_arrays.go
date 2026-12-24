package rules

import (
	"strings"

	"github.com/ecsphp/ecs-src/blink/internal/token"
	"github.com/ecsphp/ecs-src/blink/internal/tokens"
)

// Symplify's array helpers (ArrayBlockInfoFinder, ArrayAnalyzer, TokenSkipper,
// TokensNewliner), ported as they are, quirks included.

func isPunctAt(s *tokens.Stream, i int, v string) bool {
	return i >= 0 && i < s.Len() && s.Kind(i) == token.Punct && s.At(i).Value == v
}

func isKeywordAt(s *tokens.Stream, i int, v string) bool {
	return i >= 0 && i < s.Len() && s.Kind(i) == token.Keyword && strings.EqualFold(s.At(i).Value, v)
}

// isSymplifyDestructuring is isDestructuringAssignOpen, also for a "[" nested
// in a destructuring target: "[$a, [$b]] = ...".
func isSymplifyDestructuring(s *tokens.Stream, open int) bool {
	if isDestructuringAssignOpen(s, open) {
		return true
	}
	depth := 0
	for j := open - 1; j >= 0; j-- {
		if s.Kind(j) != token.Punct {
			continue
		}
		switch s.At(j).Value {
		case ")", "]", "}":
			depth++
		case "(", "[", "{":
			if depth == 0 {
				return s.At(j).Value == "[" && isSymplifyDestructuring(s, j)
			}
			depth--
		case ";":
			if depth == 0 {
				return false
			}
		}
	}
	return false
}

// isSymplifyArrayLiteral reports a "[" that opens an array, like
// CT::T_ARRAY_SQUARE_BRACE_OPEN.
func isSymplifyArrayLiteral(s *tokens.Stream, i int) bool {
	return isPunctAt(s, i, "[") && isArrayLiteralOpen(s, i) && !isSymplifyDestructuring(s, i)
}

// arrayOpenerAt returns the bracket of the array that opens at i, like
// ARRAY_OPEN_TOKENS: the "[" or the "(" after "array"; -1 for none.
func arrayOpenerAt(s *tokens.Stream, i int) int {
	if isPunctAt(s, i, "[") {
		if isSymplifyArrayLiteral(s, i) {
			return i
		}
		return -1
	}
	if !isKeywordAt(s, i, "array") {
		return -1
	}
	if open := sigNext(s, i); isPunctAt(s, open, "(") {
		return open
	}
	return -1
}

type arrayBlock struct{ start, end int }

// arrayBlocks returns the arrays Symplify's ArrayBlockInfoFinder finds, the
// last one first.
func arrayBlocks(s *tokens.Stream) []arrayBlock {
	var blocks []arrayBlock
	for i := s.Len() - 1; i >= 0; i-- {
		start := arrayOpenerAt(s, i)
		if start < 0 {
			continue
		}
		if end := s.MatchForward(start); end >= 0 {
			blocks = append(blocks, arrayBlock{start, end})
		}
	}
	return blocks
}

// skipBlockReversed is Symplify's TokenSkipper::skipBlocksReversed(): an
// attribute, a "(...)" or an array is skipped, a "{...}" is not.
func skipBlockReversed(s *tokens.Stream, i int) int {
	if s.Kind(i) == token.AttributeEnd {
		if start := s.AttributeStartOf(i); start >= 0 {
			return start
		}
		return i
	}
	closes := isPunctAt(s, i, ")")
	if !closes && isPunctAt(s, i, "]") {
		o := s.MatchBackward(i)
		closes = o >= 0 && isSymplifyArrayLiteral(s, o)
	}
	if closes {
		if o := s.MatchBackward(i); o >= 0 {
			return o
		}
	}
	return i
}

// isIndexedList is Symplify's ArrayAnalyzer::isIndexedList(). The end can be
// stale, as the analyzer gets it before line breaks in nested arrays move it.
func isIndexedList(s *tokens.Stream, start, end int) bool {
	i := min(end, s.Len())
	for i > start+1 {
		i--
		i = skipBlockReversed(s, i)
		if isPunctAt(s, i, "=>") {
			return true
		}
	}
	return false
}

func hasLineFeed(s *tokens.Stream, i int) bool {
	return strings.IndexByte(s.At(i).Value, '\n') >= 0
}

// ensureWhitespace is Tokens::ensureWhitespaceAtIndex(): a whitespace at i
// becomes v, else v goes in at i + offset. True when the source changed.
func ensureWhitespace(s *tokens.Stream, i, offset int, v string) bool {
	if s.Kind(i) == token.Whitespace {
		if s.At(i).Value == v {
			return false
		}
		s.SetValue(i, v)
		return true
	}
	s.InsertAt(i+offset, token.Token{Kind: token.Whitespace, Value: v})
	return true
}

// newlineItems is Symplify's TokensNewliner::breakItems(); calls for
// LineKind::CALLS.
func newlineItems(s *tokens.Stream, start, end int, calls bool) bool {
	level := symplifyIndentLevel(s, start)
	indent := s.Indent()
	current := "\n" + strings.Repeat(indent, level)
	item := "\n" + strings.Repeat(indent, level+1)
	var changed bool
	if calls && breaksBeforeArrayEnd(s, start, end) {
		changed = ensureWhitespace(s, end-1, 0, current)
	} else {
		changed = ensureWhitespace(s, end-1, 1, current)
	}
	for i := end; i > start; {
		i--
		i = skipBlockReversed(s, i)
		if s.At(i).Value != "," || hasLineFeed(s, i+1) {
			continue
		}
		if i+2 < s.Len() && isComment(s.At(i+2)) {
			continue
		}
		if ensureWhitespace(s, i+1, 0, item) {
			changed = true
		}
	}
	next := start + 1
	var opened bool
	switch {
	case s.Kind(next) == token.Whitespace:
		opened = ensureWhitespace(s, next, 0, item)
	case opensArrayToken(s, next) && !isSymplifyMethodCall(s, start):
		opened = ensureWhitespace(s, next, 1, item)
	default:
		opened = ensureWhitespace(s, start, 1, item)
	}
	return changed || opened
}

// breaksBeforeArrayEnd is LineLengthCloserTransformer::shouldAddNewlineEarlier()
// for "method([...])". Its TokenFinder takes the token before end and the one
// three before it.
func breaksBeforeArrayEnd(s *tokens.Stream, start, end int) bool {
	closesArray := func(i int) bool {
		if !isPunctAt(s, i, "]") {
			return false
		}
		o := s.MatchBackward(i)
		return o >= 0 && isSymplifyArrayLiteral(s, o)
	}
	if isSymplifyMethodCall(s, start) || end < 3 || !closesArray(end-1) {
		return false
	}
	before := end - 3
	return s.Kind(before) != token.Whitespace && !closesArray(before) && !isSymplifyArrayLiteral(s, before)
}

func opensArrayToken(s *tokens.Stream, i int) bool {
	return isSymplifyArrayLiteral(s, i) || (isKeywordAt(s, i, "array") && isPunctAt(s, sigNext(s, i), "("))
}

// isSymplifyMethodCall is Symplify's CallAnalyzer::isMethodCall(): a "->"
// comes before any single space.
func isSymplifyMethodCall(s *tokens.Stream, i int) bool {
	for j := i - 1; j >= 0; j-- {
		if isPunctAt(s, j, "->") {
			return true
		}
		if s.Kind(j) == token.Whitespace && s.At(j).Value == " " {
			return false
		}
	}
	return false
}

// symplifyIndentLevel is Symplify's IndentDetector::detectOnPosition().
func symplifyIndentLevel(s *tokens.Stream, start int) int {
	indent := s.Indent()
	for i := start; i > 0; i-- {
		v := s.At(i).Value
		lineBreak := strings.LastIndexByte(v, '\n')
		onlySpaces := strings.Trim(v, " ") == ""
		if (s.Kind(i) == token.Whitespace && !onlySpaces) || lineBreak >= 0 {
			return strings.Count(v[max(lineBreak, 0):], indent)
		}
	}
	return 0
}
