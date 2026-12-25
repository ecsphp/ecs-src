package rules

import (
	"strings"

	"github.com/ecsphp/ecs-src/blink/internal/lexer"
	"github.com/ecsphp/ecs-src/blink/internal/token"
	"github.com/ecsphp/ecs-src/blink/internal/tokens"
)

// PHP-CS-Fixer: https://github.com/PHP-CS-Fixer/PHP-CS-Fixer/blob/master/src/Fixer/PhpTag/FullOpeningTagFixer.php
//
// FullOpeningTag replaces the short open tag "<?" with "<?php". "<?=" is left
// alone. A "<?" is inline HTML until then, as PHP runs with short_open_tag off.
type FullOpeningTag struct{}

func (FullOpeningTag) Name() string {
	return `PhpCsFixer\Fixer\PhpTag\FullOpeningTagFixer`
}

func (FullOpeningTag) SourceURL() string {
	return "https://github.com/PHP-CS-Fixer/PHP-CS-Fixer/blob/master/src/Fixer/PhpTag/FullOpeningTagFixer.php"
}

func (FullOpeningTag) Fix(s *tokens.Stream) bool {
	changed := false
	for i := range s.Len() {
		t := s.At(i)
		if t.Kind == token.OpenTag && t.Value != "<?php" && strings.EqualFold(t.Value, "<?php") {
			s.SetValue(i, "<?php") // "<?PHP"
			changed = true
		}
	}
	// each new tag turns the inline HTML after it into code, where a "<?" of a
	// string or a comment stays
	for at := shortOpenTag(s); at >= 0; at = shortOpenTag(s) {
		src := s.Render()
		s.ReplaceRange(0, s.Len()-1, lexer.Lex(src[:at]+"<?php"+src[at+2:]))
		changed = true
	}
	return changed
}

// shortOpenTag returns the offset in the source of the first "<?" of inline
// HTML that whitespace or the end of the file follows, -1 when there is none.
func shortOpenTag(s *tokens.Stream) int {
	offset := 0
	for i := range s.Len() {
		t := s.At(i)
		if t.Kind == token.InlineHTML {
			v := t.Value
			for at := 0; at+1 < len(v); at++ {
				if v[at] != '<' || v[at+1] != '?' {
					continue
				}
				if at+2 == len(v) {
					if i+1 == s.Len() {
						return offset + at
					}
				} else if c := v[at+2]; c == ' ' || (c >= '\t' && c <= '\r') {
					return offset + at
				}
			}
		}
		offset += len(t.Value)
	}
	return -1
}

// PHP-CS-Fixer: https://github.com/PHP-CS-Fixer/PHP-CS-Fixer/blob/master/src/Fixer/PhpTag/NoClosingTagFixer.php
//
// NoClosingTag removes the trailing "?>" from a file that is only PHP (no inline
// HTML), leaving a single trailing newline.
type NoClosingTag struct{}

func (NoClosingTag) Name() string {
	return `PhpCsFixer\Fixer\PhpTag\NoClosingTagFixer`
}

func (NoClosingTag) SourceURL() string {
	return "https://github.com/PHP-CS-Fixer/PHP-CS-Fixer/blob/master/src/Fixer/PhpTag/NoClosingTagFixer.php"
}

func (NoClosingTag) Fix(s *tokens.Stream) bool {
	last := -1
	openTags := 0
	for i := range s.Len() {
		t := s.At(i)
		// real inline HTML means a templating file; whitespace-only inline HTML
		// (e.g. the newline the lexer emits after "?>") does not count
		if t.Kind == token.InlineHTML && strings.TrimSpace(t.Value) != "" {
			return false
		}
		if t.Kind == token.OpenTag {
			openTags++
		}
		if t.Kind == token.CloseTag {
			last = i
		}
	}
	// only a monolithic file (one "<?php" block) loses its closing tag; several
	// blocks ("?> <?php") are a template, even when the gap is whitespace only
	if openTags > 1 {
		return false
	}
	if last < 0 {
		return false
	}
	// only whitespace (or whitespace-only inline HTML) may follow the final "?>"
	for j := last + 1; j < s.Len(); j++ {
		k := s.At(j).Kind
		if k == token.Whitespace {
			continue
		}
		if k == token.InlineHTML && strings.TrimSpace(s.At(j).Value) == "" {
			continue
		}
		return false
	}
	for k := s.Len() - 1; k >= last; k-- {
		s.RemoveAt(k)
	}
	// normalize EOF to exactly one trailing newline (idempotent with eof rule)
	if s.Len() > 0 {
		li := s.Len() - 1
		if s.At(li).Kind == token.Whitespace {
			s.SetValue(li, "\n")
		} else {
			s.InsertAt(s.Len(), token.Token{Kind: token.Whitespace, Value: "\n"})
		}
	}
	return true
}
