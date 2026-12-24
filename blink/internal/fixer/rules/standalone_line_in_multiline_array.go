package rules

import (
	"strings"

	"github.com/ecsphp/ecs-src/blink/internal/token"
	"github.com/ecsphp/ecs-src/blink/internal/tokens"
)

// Symplify: https://github.com/symplify/coding-standard/blob/main/src/Fixer/ArrayNotation/StandaloneLineInMultilineArrayFixer.php
//
// StandaloneLineInMultilineArray puts each item of an associative array literal
// on its own line. Unlike ArrayListItemNewline it also reflows arrays that are
// already spread across lines, and it does not add a trailing comma. Matching
// the upstream fix(), the first array that must be skipped (a non-associative
// array, or a lone non-array item not introduced by "=>") stops the whole pass.
type StandaloneLineInMultilineArray struct{}

func (StandaloneLineInMultilineArray) Name() string {
	return `Symplify\CodingStandard\Fixer\ArrayNotation\StandaloneLineInMultilineArrayFixer`
}

func (StandaloneLineInMultilineArray) SourceURL() string {
	return "https://github.com/symplify/coding-standard/blob/main/src/Fixer/ArrayNotation/StandaloneLineInMultilineArrayFixer.php"
}

func (StandaloneLineInMultilineArray) Fix(s *tokens.Stream) bool {
	changed := false
	for open := 0; open < s.Len(); open++ {
		if s.At(open).Kind != token.Punct || s.At(open).Value != "[" {
			continue
		}
		if !isArrayLiteralOpen(s, open) {
			continue
		}
		if isDestructuringAssignOpen(s, open) {
			continue // destructuring target, not an array literal
		}
		closeIdx := s.MatchForward(open)
		if closeIdx < 0 || sigNext(s, open) == closeIdx {
			continue // empty []
		}
		if standaloneArrayShouldSkip(s, open, closeIdx) {
			return changed // upstream fix() returns on the first skipped array
		}
		if breakArrayItems(s, open, closeIdx) {
			changed = true
		}
	}
	return changed
}

// standaloneArrayShouldSkip mirrors shouldSkipNestedArrayValue.
func standaloneArrayShouldSkip(s *tokens.Stream, open, closeIdx int) bool {
	if !arrayHasTopLevelArrow(s, open, closeIdx) {
		return true // not an associative array
	}
	count, firstIsArray := arrayItemInfo(s, open, closeIdx)
	if count == 1 && !firstIsArray {
		prev := sigPrev(s, open)
		if prev < 0 {
			return false
		}
		return s.At(prev).Value != "=>"
	}
	return false
}

// arrayItemInfo returns the top-level item count and whether the first item's
// value is itself an array.
func arrayItemInfo(s *tokens.Stream, open, closeIdx int) (count int, firstIsArray bool) {
	count = 1
	depth := 0
	firstArrowChecked := false
	for j := open + 1; j < closeIdx; j++ {
		t := s.At(j)
		if t.Kind == token.Punct {
			switch t.Value {
			case "(", "[", "{":
				depth++
				continue
			case ")", "]", "}":
				depth--
				continue
			case ",":
				if depth == 0 && sigNext(s, j) != closeIdx {
					count++
				}
				continue
			case "=>":
				if depth == 0 && !firstArrowChecked {
					firstArrowChecked = true
					if v := sigNext(s, j); v >= 0 && s.At(v).Kind == token.Punct && s.At(v).Value == "[" {
						firstIsArray = true
					}
				}
				continue
			}
		}
	}
	return count, firstIsArray
}

// breakArrayItems ports TokensNewliner::breakItems: the closer, the commas from
// the last one, then the opener get their line break.
func breakArrayItems(s *tokens.Stream, open, closeIdx int) bool {
	base := lineIndentBefore(s, open)
	item := "\n" + base + s.Indent()
	changed := ensureSpaceAt(s, closeIdx-1, closeIdx, "\n"+base)
	for i := closeIdx - 1; i > open; i-- {
		i = itemsBlockStart(s, i)
		if isPunctVal(s, i, ",") && !commaEndsItem(s, i) && editSlotAfter(s, i, item) {
			changed = true
		}
	}
	at := open + 1
	if isPunctVal(s, open+1, "[") && !isSymplifyMethodCall(s, open) {
		at = open + 2 // Symplify breaks the line inside the nested array
	}
	if ensureSpaceAt(s, open+1, at, item) {
		changed = true
	}
	return changed
}

// ensureSpaceAt ports Tokens::ensureWhitespaceAtIndex: the whitespace at i
// becomes v, or v goes in at the given place.
func ensureSpaceAt(s *tokens.Stream, i, at int, v string) bool {
	if s.At(i).Kind == token.Whitespace {
		if s.At(i).Value == v {
			return false
		}
		s.SetValue(i, v)
		return true
	}
	s.InsertAt(at, token.Token{Kind: token.Whitespace, Value: v})
	return true
}

// itemsBlockStart ports TokenSkipper::skipBlocksReversed: the start of the
// attribute, parentheses or brackets that end at i.
func itemsBlockStart(s *tokens.Stream, i int) int {
	if start := s.AttributeStartOf(i); start >= 0 {
		return start
	}
	if isPunctVal(s, i, ")") || isPunctVal(s, i, "]") {
		if start := s.MatchBackward(i); start >= 0 {
			return start
		}
	}
	return i
}

// commaEndsItem reports a line break or a comment right after the comma.
func commaEndsItem(s *tokens.Stream, comma int) bool {
	if comma+1 < s.Len() && strings.Contains(s.At(comma+1).Value, "\n") {
		return true
	}
	return comma+2 < s.Len() && isComment(s.At(comma+2))
}

// isSymplifyMethodCall ports CallAnalyzer::isMethodCall: a "->" comes before
// the bracket, sooner than a single space.
func isSymplifyMethodCall(s *tokens.Stream, open int) bool {
	for j := open - 1; j >= 0; j-- {
		t := s.At(j)
		if t.Value == "->" {
			return true
		}
		if t.Kind == token.Whitespace && t.Value == " " {
			return false
		}
	}
	return false
}
