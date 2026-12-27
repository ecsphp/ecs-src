package rules

import (
	"strings"

	"github.com/ecsphp/ecs-src/blink/internal/token"
	"github.com/ecsphp/ecs-src/blink/internal/tokens"
)

// PHP_CodeSniffer: https://github.com/PHPCSStandards/PHP_CodeSniffer/blob/4.x/src/Standards/Zend/Sniffs/Files/ClosingTagSniff.php
//
// ZendClosingTag replaces a closing tag ending the file with a line ending, and
// adds the ";" the tag stood in for: "<?php foo() ?>" -> "<?php foo();\n".
type ZendClosingTag struct{}

func (ZendClosingTag) Name() string {
	return `PHP_CodeSniffer\Standards\Zend\Sniffs\Files\ClosingTagSniff`
}

func (ZendClosingTag) SourceURL() string {
	return "https://github.com/PHPCSStandards/PHP_CodeSniffer/blob/4.x/src/Standards/Zend/Sniffs/Files/ClosingTagSniff.php"
}

func (ZendClosingTag) Fix(s *tokens.Stream) bool {
	if !phpcsHasOpenTag(s, false) {
		return false
	}
	return phpcsRemoveFinalCloseTag(s)
}

// phpcsRemoveFinalCloseTag replaces a "?>" that is the file's last non-blank token
// with a line ending, adding the ";" the statement before it needs.
func phpcsRemoveFinalCloseTag(s *tokens.Stream) bool {
	last := s.Len() - 1
	for ; last > 0; last-- {
		if strings.Trim(s.At(last).Value, " \t\n\r\x00\x0B") != "" {
			break
		}
	}
	if last < 0 || s.At(last).Kind != token.CloseTag {
		return false
	}
	eol := phpcsEolChar(s)
	// no longer around a "?>", so it is one whitespace, and none of it is HTML
	start := last
	space := eol
	if last > 0 && s.At(last-1).Kind == token.Whitespace {
		start--
		space = s.At(start).Value + eol
	}
	var after strings.Builder
	for i := last + 1; i < s.Len(); i++ {
		after.WriteString(s.At(i).Value)
	}
	// PHP's close tag token takes one newline right after "?>" along with it
	rest, ok := strings.CutPrefix(after.String(), "\r\n")
	if !ok {
		rest = strings.TrimPrefix(rest, "\n")
	}
	s.ReplaceRange(start, s.Len()-1, []token.Token{{Kind: token.Whitespace, Value: space + rest}})
	prev := start - 1
	for prev >= 0 && isPhpcsEmpty(s.At(prev)) {
		prev--
	}
	if prev < 0 {
		return true
	}
	if p := s.At(prev); p.Value != ";" && p.Value != "}" && (p.Kind != token.OpenTag || strings.HasPrefix(p.Value, "<?=")) {
		s.SetValue(prev, p.Value+";")
	}
	return true
}
