package rules

import (
	"strings"

	"github.com/ecsphp/ecs-src/blink/internal/token"
	"github.com/ecsphp/ecs-src/blink/internal/tokens"
)

// Symplify: https://github.com/ecsphp/ecs-src/blob/main/packages/coding-standard/src/Fixer/Spacing/StandaloneLineSymfonyAttributeParamFixer.php
//
// StandaloneLineSymfonyAttributeParam puts each argument of an allow-listed
// Symfony attribute on its own line, with Symplify's TokensNewliner.
// #[AsCommand] always breaks; every other listed attribute only when it has 2
// or more arguments.
type StandaloneLineSymfonyAttributeParam struct{}

const alwaysBreakAttributeShortName = "AsCommand"

var symfonyAttributeShortNames = map[string]bool{
	"AsCommand":         true,
	"Route":             true,
	"Autowire":          true,
	"AutowireIterator":  true,
	"AutowireLocator":   true,
	"AsAlias":           true,
	"AsDecorator":       true,
	"AsTaggedItem":      true,
	"When":              true,
	"AsEventListener":   true,
	"AsMessageHandler":  true,
	"AsController":      true,
	"MapRequestPayload": true,
	"MapQueryParameter": true,
	"MapQueryString":    true,
	"MapEntity":         true,
	"IsGranted":         true,
}

func (StandaloneLineSymfonyAttributeParam) Name() string {
	return `Symplify\CodingStandard\Fixer\Spacing\StandaloneLineSymfonyAttributeParamFixer`
}

func (StandaloneLineSymfonyAttributeParam) SourceURL() string {
	return "https://github.com/ecsphp/ecs-src/blob/main/packages/coding-standard/src/Fixer/Spacing/StandaloneLineSymfonyAttributeParamFixer.php"
}

func (StandaloneLineSymfonyAttributeParam) Fix(s *tokens.Stream) bool {
	changed := false
	for i := s.Len() - 1; i >= 0; i-- {
		if s.Kind(i) != token.AttributeStart {
			continue
		}
		end := s.AttributeEnd(i)
		open := -1
		for j := i + 1; j < s.Len(); j++ {
			if isPunctAt(s, j, "(") {
				open = j
				break
			}
		}
		if open < 0 || end < 0 || open > end {
			continue
		}
		name := sigPrev(s, open)
		if name < 0 || s.Kind(name) != token.Ident || !symfonyAttributeShortNames[s.At(name).Value] {
			continue
		}
		closeIdx := s.MatchForward(open)
		if closeIdx < 0 || sigNext(s, open) == closeIdx {
			continue
		}
		// AsCommand always breaks, the others with 2 or more arguments
		if s.At(name).Value != alwaysBreakAttributeShortName && symfonyAttributeArgumentCount(s, open, closeIdx) < 2 {
			continue
		}
		if newlineItems(s, open, closeIdx, true) {
			changed = true
		}
	}
	return changed
}

// symfonyAttributeArgumentCount is the fixer's countArguments(): "{" does not
// nest.
func symfonyAttributeArgumentCount(s *tokens.Stream, open, closeIdx int) int {
	count, depth := 1, 0
	for i := open + 1; i < closeIdx; i++ {
		switch s.At(i).Value {
		case "(", "[", "#[":
			depth++
		case ")", "]":
			depth--
		case ",":
			if depth == 0 {
				count++
			}
		}
	}
	return count
}

// matchParen returns the index of the ")" matching the "(" at open, or -1.
// Heredoc/nowdoc bodies are opaque, so brackets inside them do not shift depth.
func matchParen(attr string, open int) int {
	depth := 0
	for j := open; j < len(attr); j++ {
		if attr[j] == '<' && strings.HasPrefix(attr[j:], "<<<") {
			if end := heredocEnd(attr, j); end > j {
				j = end - 1
				continue
			}
		}
		switch attr[j] {
		case '(', '[':
			depth++
		case ')', ']':
			depth--
			if depth == 0 {
				return j
			}
		}
	}
	return -1
}

// heredocEnd returns the index just past the closing label of the heredoc or
// nowdoc that starts at s[start:] (which must begin with "<<<"), or -1 if the
// document is malformed. The body between the opening line and the closing
// label is opaque: its commas, quotes and brackets are never PHP tokens.
func heredocEnd(s string, start int) int {
	i := start + 3
	for i < len(s) && (s[i] == ' ' || s[i] == '\t') {
		i++
	}
	quote := byte(0)
	if i < len(s) && (s[i] == '\'' || s[i] == '"') {
		quote = s[i]
		i++
	}
	labelStart := i
	for i < len(s) && isLabelChar(s[i]) {
		i++
	}
	label := s[labelStart:i]
	if label == "" {
		return -1
	}
	if quote != 0 {
		if i >= len(s) || s[i] != quote {
			return -1
		}
		i++
	}

	for {
		nl := strings.IndexByte(s[i:], '\n')
		if nl < 0 {
			return -1
		}
		lineStart := i + nl + 1
		j := lineStart
		for j < len(s) && (s[j] == ' ' || s[j] == '\t') {
			j++
		}
		if strings.HasPrefix(s[j:], label) {
			after := j + len(label)
			if after >= len(s) || !isLabelChar(s[after]) {
				return after
			}
		}
		i = lineStart
	}
}

func isLabelChar(c byte) bool {
	return c == '_' || (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') || (c >= '0' && c <= '9')
}

// splitTopLevelArgs splits the argument list on top-level commas, trimming each
// segment. The second return value reports whether the list ended with a
// top-level trailing comma, so the caller can preserve it.
func splitTopLevelArgs(inner string) ([]string, bool) {
	var args []string
	depth := 0
	start := 0
	inString := byte(0)
	for j := 0; j < len(inner); j++ {
		c := inner[j]
		if inString != 0 {
			switch c {
			case '\\':
				j++
			case inString:
				inString = 0
			}
			continue
		}
		if c == '<' && strings.HasPrefix(inner[j:], "<<<") {
			if end := heredocEnd(inner, j); end > j {
				j = end - 1
				continue
			}
		}
		switch c {
		case '\'', '"':
			inString = c
		case '(', '[', '{':
			depth++
		case ')', ']', '}':
			depth--
		case ',':
			if depth == 0 {
				args = append(args, strings.TrimSpace(inner[start:j]))
				start = j + 1
			}
		}
	}
	trailingComma := strings.TrimSpace(inner[start:]) == "" && len(args) > 0
	if last := strings.TrimSpace(inner[start:]); last != "" {
		args = append(args, last)
	}
	return args, trailingComma
}
