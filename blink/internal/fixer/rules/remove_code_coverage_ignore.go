package rules

import (
	"regexp"
	"strings"

	"github.com/ecsphp/ecs-src/blink/internal/token"
	"github.com/ecsphp/ecs-src/blink/internal/tokens"
)

// RemoveCodeCoverageIgnore drops @codeCoverageIgnore(Start|End) comments and
// docblock tags, with their lines.
type RemoveCodeCoverageIgnore struct{}

var (
	codeCoverageIgnoreCommentRe = regexp.MustCompile(`(?s)^(//|#|/\*)[\t\n\v\f\r ]*@codeCoverageIgnore(Start|End)?\b.*$`)
	codeCoverageIgnoreDocTagRe  = regexp.MustCompile(`(?m)^[ \t]*\*[ \t]*@codeCoverageIgnore(Start|End)?\b[^\n]*\n`)
	// PCRE \s also matches the vertical tab, Go's does not
	codeCoverageIgnoreEmptyDocRe = regexp.MustCompile(`^/\*\*[\t\n\v\f\r *]*\*/$`)
	// PHP: #\n[ \t]*\*[ \t]*(?=\n[ \t]*\*/$)#, Go has no lookahead
	codeCoverageIgnoreEmptyLastLineRe = regexp.MustCompile(`\n[ \t]*\*[ \t]*(\n[ \t]*\*/)$`)
)

func (RemoveCodeCoverageIgnore) Name() string {
	return `Symplify\CodingStandard\Fixer\Commenting\RemoveCodeCoverageIgnoreFixer`
}

func (RemoveCodeCoverageIgnore) SourceURL() string {
	return "https://github.com/ecsphp/ecs-src/blob/main/packages/coding-standard/src/Fixer/Commenting/RemoveCodeCoverageIgnoreFixer.php"
}

func (RemoveCodeCoverageIgnore) IsCandidate(s *tokens.Stream) bool {
	x := s.Index()
	return x.HasKind(token.Comment) || x.HasKind(token.DocComment)
}

func (RemoveCodeCoverageIgnore) Fix(s *tokens.Stream) bool {
	changed := false
	for i := s.Len() - 1; i >= 0; i-- {
		t := s.At(i)
		if !strings.Contains(t.Value, "@codeCoverageIgnore") {
			continue
		}

		if t.Kind == token.Comment {
			if codeCoverageIgnoreCommentRe.MatchString(t.Value) {
				removeCodeCoverageIgnoreWithItsLine(s, i)
				changed = true
			}
			continue
		}

		if t.Kind != token.DocComment {
			continue
		}

		doc := codeCoverageIgnoreDocTagRe.ReplaceAllString(t.Value, "")
		if codeCoverageIgnoreEmptyDocRe.MatchString(doc) {
			removeCodeCoverageIgnoreWithItsLine(s, i)
			changed = true
			continue
		}

		doc = codeCoverageIgnoreEmptyLastLineRe.ReplaceAllString(doc, "$1")
		if doc != t.Value {
			s.SetValue(i, doc)
			changed = true
		}
	}
	return changed
}

// removeCodeCoverageIgnoreWithItsLine clears the token at i, and the space before
// it after code, or its own line, and blank lines above a closing brace.
//
// PHP-CS-Fixer sees the whitespace a little differently: "<?php" holds the line
// break after it, and WhitespacyCommentTransformer moves the trailing whitespace
// of a comment into the whitespace token after it. head and tail are the parts
// of the token before i that PHP sees elsewhere.
func removeCodeCoverageIgnoreWithItsLine(s *tokens.Stream, i int) {
	removeCodeCoverageIgnoreClear(s, i)

	if i == 0 || !codeCoverageIgnoreIsWhitespace(s.At(i-1)) {
		return
	}

	value := s.At(i - 1).Value
	head, tail := "", ""
	if i >= 2 {
		before := s.At(i - 2)
		if before.Kind == token.OpenTag && strings.EqualFold(before.Value, "<?php") {
			head = value[:codeCoverageIgnoreOpenTagBreak(value)]
		} else if before.Kind == token.Comment {
			tail = codeCoverageIgnoreTrailingWhitespace(before.Value)
		}
	}
	prev := tail + value[len(head):]
	if prev == "" {
		// all of it belongs to "<?php", so PHP sees no whitespace before the comment
		return
	}

	lastNewline := strings.LastIndexByte(prev, '\n')
	if lastNewline < 0 {
		removeCodeCoverageIgnoreSetPrevious(s, i, head, tail, "")
		return
	}

	next := codeCoverageIgnoreNextNonEmpty(s, i)
	if next < 0 || !codeCoverageIgnoreIsWhitespace(s.At(next)) || !strings.Contains(s.At(next).Value, "\n") {
		return
	}

	afterNext := codeCoverageIgnoreNextNonEmpty(s, next)
	if afterNext >= 0 && codeCoverageIgnoreIsBlockBraceClose(s, afterNext) {
		removeCodeCoverageIgnoreSetPrevious(s, i, head, tail, "")
		return
	}
	removeCodeCoverageIgnoreSetPrevious(s, i, head, tail, prev[:lastNewline])
}

// removeCodeCoverageIgnoreClear clears the comment at i; its trailing whitespace
// stays, joined to the whitespace after it.
func removeCodeCoverageIgnoreClear(s *tokens.Stream, i int) {
	trailing := ""
	if s.At(i).Kind == token.Comment {
		trailing = codeCoverageIgnoreTrailingWhitespace(s.At(i).Value)
	}
	if trailing == "" {
		s.SetValue(i, "")
		return
	}
	if i+1 < s.Len() && codeCoverageIgnoreIsWhitespace(s.At(i+1)) {
		s.SetValue(i, "")
		s.Set(i+1, token.Token{Kind: token.Whitespace, Value: trailing + s.At(i+1).Value, Pos: s.At(i + 1).Pos})
		return
	}
	s.Set(i, token.Token{Kind: token.Whitespace, Value: trailing, Pos: s.At(i).Pos})
}

// removeCodeCoverageIgnoreSetPrevious writes content as PHP's whitespace before
// the comment at i, keeping the "<?php" line break in head.
func removeCodeCoverageIgnoreSetPrevious(s *tokens.Stream, i int, head, tail, content string) {
	if tail != "" {
		if strings.HasPrefix(content, tail) {
			s.SetValue(i-1, content[len(tail):])
			return
		}
		comment := s.At(i - 2).Value
		s.SetValue(i-2, comment[:len(comment)-len(tail)])
	}
	s.SetValue(i-1, head+content)
}

// codeCoverageIgnoreOpenTagBreak is the length of the whitespace "<?php" takes
// from value.
func codeCoverageIgnoreOpenTagBreak(value string) int {
	if strings.HasPrefix(value, "\r\n") {
		return 2
	}
	if value != "" && strings.ContainsRune(" \t\n\r", rune(value[0])) {
		return 1
	}
	return 0
}

// codeCoverageIgnoreTrailingWhitespace is what rtrim() removes from value.
func codeCoverageIgnoreTrailingWhitespace(value string) string {
	return value[len(strings.TrimRight(value, " \t\n\r\x00\x0B")):]
}

// codeCoverageIgnoreIsBlockBraceClose is PHP-CS-Fixer's equals('}'): a "}" that
// BraceTransformer leaves plain, not one of a dynamic property or variable, a
// group import, a class constant fetch nor a property hook list.
func codeCoverageIgnoreIsBlockBraceClose(s *tokens.Stream, i int) bool {
	if !isPunctVal(s, i, "}") {
		return false
	}
	open := s.MatchBackward(i)
	return open < 0 || bosIsPlainBrace(s, open)
}

// codeCoverageIgnoreIsWhitespace mirrors PHP-CS-Fixer's Token::isWhitespace(),
// which also holds for a cleared token.
func codeCoverageIgnoreIsWhitespace(t token.Token) bool {
	return t.Kind == token.Whitespace || t.Value == ""
}

func codeCoverageIgnoreNextNonEmpty(s *tokens.Stream, i int) int {
	for j := i + 1; j < s.Len(); j++ {
		if s.At(j).Value != "" {
			return j
		}
	}
	return -1
}
