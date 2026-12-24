package rules

import (
	"cmp"
	"slices"

	"github.com/ecsphp/ecs-src/blink/internal/tokens"
)

// Symplify: https://github.com/ecsphp/ecs-src/blob/main/packages/coding-standard/src/Fixer/ArrayNotation/ArrayOpenerAndCloserNewlineFixer.php
//
// ArrayOpenerAndCloserNewline puts the brackets of an array with keys on their
// own lines. Like Symplify, the brackets are found once and fixed from the last
// one, so the end of an array can be stale when its opener is fixed.
type ArrayOpenerAndCloserNewline struct{}

func (ArrayOpenerAndCloserNewline) Name() string {
	return `Symplify\CodingStandard\Fixer\ArrayNotation\ArrayOpenerAndCloserNewlineFixer`
}

func (ArrayOpenerAndCloserNewline) SourceURL() string {
	return "https://github.com/ecsphp/ecs-src/blob/main/packages/coding-standard/src/Fixer/ArrayNotation/ArrayOpenerAndCloserNewlineFixer.php"
}

func (ArrayOpenerAndCloserNewline) Fix(s *tokens.Stream) bool {
	type border struct {
		at       int
		isOpener bool
		block    arrayBlock
	}
	var borders []border
	for _, b := range arrayBlocks(s) {
		borders = append(borders, border{b.start, true, b}, border{b.end, false, b})
	}
	slices.SortFunc(borders, func(a, b border) int { return cmp.Compare(b.at, a.at) })
	changed := false
	for _, b := range borders {
		start, end := b.block.start, b.block.end
		next := sigNext(s, start)
		if next < 0 || arrayOpenerAt(s, next) >= 0 || isPunctAt(s, next, "]") || isPunctAt(s, next, ")") {
			continue
		}
		if !isIndexedList(s, start, end) {
			continue
		}
		at, offset := end-1, 1
		if b.isOpener {
			at, offset = start+1, 0
		}
		// the heredoc end of PHP has no line feed, the one before it is its text's
		if at >= s.Len() || hasLineFeed(s, at) && (b.isOpener || !s.At(at).EndsHeredoc()) {
			continue
		}
		if ensureWhitespace(s, at, offset, "\n") {
			changed = true
		}
	}
	return changed
}
