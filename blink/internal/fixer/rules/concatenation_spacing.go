package rules

import (
	"strings"

	"github.com/ecsphp/ecs-src/blink/internal/fixer"
	"github.com/ecsphp/ecs-src/blink/internal/token"
	"github.com/ecsphp/ecs-src/blink/internal/tokens"
)

// PHP_CodeSniffer: https://github.com/PHPCSStandards/PHP_CodeSniffer/blob/4.x/src/Standards/Squiz/Sniffs/Strings/ConcatenationSpacingSniff.php
//
// ConcatenationSpacing puts exactly Spacing spaces (default 0) on both sides of
// the concat operator: "'a' . $b" -> "'a'.$b". With Spacing 0 a number next to
// the removed space is wrapped, "1 . 'x'" -> "(1).'x'", so it cannot read as a
// float. The space after a heredoc closer is kept; with IgnoreNewlines a line
// break around the operator is too.
type ConcatenationSpacing struct {
	Spacing        int
	IgnoreNewlines bool
}

func (ConcatenationSpacing) Name() string {
	return `PHP_CodeSniffer\Standards\Squiz\Sniffs\Strings\ConcatenationSpacingSniff`
}

func (ConcatenationSpacing) SourceURL() string {
	return "https://github.com/PHPCSStandards/PHP_CodeSniffer/blob/4.x/src/Standards/Squiz/Sniffs/Strings/ConcatenationSpacingSniff.php"
}

func (f ConcatenationSpacing) WithConfig(config map[string]any) fixer.Fixer {
	f.Spacing = configInt(config, "spacing", f.Spacing)
	if v, ok := config["ignoreNewlines"].(bool); ok {
		f.IgnoreNewlines = v
	}
	return f
}

// concatNewline is the spacing measured on a side of a concat that crosses a line.
const concatNewline = -1

func (r ConcatenationSpacing) Fix(s *tokens.Stream) bool {
	return slvRun(s, func(f *slvFile) {
		for i := range f.toks {
			if f.is(i, ".") {
				r.process(f, i)
			}
		}
	})
}

func (r ConcatenationSpacing) process(f *slvFile, i int) {
	// live coding: PHP_CodeSniffer needs two tokens after the operator
	if i < 2 || i+2 >= len(f.toks) {
		return
	}
	prev := f.prevEffective(i - 1)
	ignoreBefore := prev >= 0 && f.toks[prev].heredoc

	// 0 when there is no whitespace, concatNewline when the operand is on another line
	side := func(space, operand int) int {
		switch {
		case f.toks[space].kind != token.Whitespace:
			return 0
		case f.toks[operand].line != f.toks[i].line:
			return concatNewline
		}
		return f.toks[space].length
	}
	isFine := func(n int) bool {
		return n == r.Spacing || n == concatNewline && r.IgnoreNewlines
	}
	before, after := 0, side(i+1, i+2)
	if !ignoreBefore {
		before = side(i-1, i-2)
	}
	if (ignoreBefore || isFine(before)) && isFine(after) {
		return
	}

	padding := strings.Repeat(" ", r.Spacing)
	// with no space left, a number would join the operator: "1 . 2" -> "(1).(2)"
	pad := func(space, operand, anchor int) {
		if f.toks[space].kind != token.Whitespace {
			if r.Spacing > 0 {
				f.addContent(anchor, padding)
			}
			return
		}
		f.beginChangeset()
		f.replaceToken(space, padding)
		if r.Spacing == 0 && f.toks[operand].kind == token.Number {
			f.replaceToken(operand, "("+f.toks[operand].content+")")
		}
		f.endChangeset()
	}
	if !ignoreBefore && (before != concatNewline || !r.IgnoreNewlines) {
		pad(i-1, i-2, i-1)
	}
	if after != concatNewline || !r.IgnoreNewlines {
		pad(i+1, i+2, i)
	}
}
