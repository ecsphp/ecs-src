package rules

import (
	"github.com/ecsphp/ecs-src/blink/internal/tokens"
)

// Symplify: https://github.com/symplify/coding-standard/blob/main/src/Fixer/ArrayNotation/StandaloneLineInMultilineArrayFixer.php
//
// StandaloneLineInMultilineArray puts each item of an array with keys on its
// own line. Like Symplify, the first array that stays as it is stops the pass.
type StandaloneLineInMultilineArray struct{}

func (StandaloneLineInMultilineArray) Name() string {
	return `Symplify\CodingStandard\Fixer\ArrayNotation\StandaloneLineInMultilineArrayFixer`
}

func (StandaloneLineInMultilineArray) SourceURL() string {
	return "https://github.com/symplify/coding-standard/blob/main/src/Fixer/ArrayNotation/StandaloneLineInMultilineArrayFixer.php"
}

func (StandaloneLineInMultilineArray) Fix(s *tokens.Stream) bool {
	changed := false
	for i := 0; i < s.Len(); i++ {
		start := arrayOpenerAt(s, i)
		if start < 0 {
			continue
		}
		end := s.MatchForward(start)
		if end < 0 {
			continue
		}
		if standaloneArraySkips(s, start, end) {
			break
		}
		if newlineItems(s, start, end, false) {
			changed = true
		}
	}
	return changed
}

// standaloneArraySkips is shouldSkipNestedArrayValue().
func standaloneArraySkips(s *tokens.Stream, start, end int) bool {
	if !isAssociativeArray(s, start, end) {
		return true
	}
	// like ArrayWrapper::getItemCount() and isFirstItemArray(), which looks at
	// the last "=>"
	arrows, last := 0, -1
	for i := end; i > start; {
		i--
		i = skipBlockReversed(s, i)
		if isPunctAt(s, i, "=>") {
			if last < 0 {
				last = i
			}
			arrows++
		}
	}
	if arrows != 1 {
		return false
	}
	if v := nextSignificantIndex(s, last); v >= 0 && arrayOpenerAt(s, v) >= 0 {
		return false
	}
	before := sigPrev(s, start)
	return before >= 0 && !isPunctAt(s, before, "=>")
}

// isAssociativeArray is ArrayWrapper::isAssociativeArray(): parentheses are not
// skipped.
func isAssociativeArray(s *tokens.Stream, start, end int) bool {
	for i := start + 1; i < end; i++ {
		if isPunctAt(s, i, "{") {
			if e := s.MatchForward(i); e >= 0 {
				i = e
			}
		} else if open := arrayOpenerAt(s, i); open >= 0 {
			if e := s.MatchForward(open); e >= 0 {
				i = e
			}
		}
		if isPunctAt(s, i, "=>") {
			return true
		}
	}
	return false
}
