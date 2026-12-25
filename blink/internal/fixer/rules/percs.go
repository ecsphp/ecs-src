package rules

import (
	"strings"

	"github.com/ecsphp/ecs-src/blink/internal/fixer"
	"github.com/ecsphp/ecs-src/blink/internal/token"
	"github.com/ecsphp/ecs-src/blink/internal/tokens"
)

// PHP-CS-Fixer: https://github.com/PHP-CS-Fixer/PHP-CS-Fixer/blob/master/src/Fixer/Operator/NewWithParenthesesFixer.php
//
// NewWithParentheses adds parentheses to a parameterless "new": "new Foo" ->
// "new Foo()". With named_class or anonymous_class false it removes the empty
// "()" of "new Foo()" or "new class() {}" instead.
type NewWithParentheses struct {
	// SkipNamedClass and SkipAnonymousClass disable the named_class/anonymous_class options.
	SkipNamedClass     bool
	SkipAnonymousClass bool
}

func (f NewWithParentheses) WithConfig(config map[string]any) fixer.Fixer {
	if v, ok := config["named_class"].(bool); ok {
		f.SkipNamedClass = !v
	}
	if v, ok := config["anonymous_class"].(bool); ok {
		f.SkipAnonymousClass = !v
	}
	return f
}

func (NewWithParentheses) Name() string {
	return `PhpCsFixer\Fixer\Operator\NewWithParenthesesFixer`
}

func (NewWithParentheses) SourceURL() string {
	return "https://github.com/PHP-CS-Fixer/PHP-CS-Fixer/blob/master/src/Fixer/Operator/NewWithParenthesesFixer.php"
}

// skipNewAttributes returns the token after the attributes of "new #[A] class"
// from j, or -1 when an attribute has arguments: PHP-CS-Fixer stops at their
// "(" and leaves it.
func skipNewAttributes(s *tokens.Stream, j int) int {
	for j < s.Len() && s.Kind(j) == token.AttributeStart {
		end := s.AttributeEnd(j)
		if end < 0 {
			return -1
		}
		for k := j + 1; k < end; k++ {
			if isPunctAt(s, k, "(") || isPunctAt(s, k, ",") {
				return -1
			}
		}
		j = skipWhitespace(s, end+1)
	}
	return j
}

func (f NewWithParentheses) Fix(s *tokens.Stream) bool {
	changed := false
	for i := 0; i < s.Len(); i++ {
		t := s.At(i)
		if t.Kind != token.Keyword || strings.ToLower(t.Value) != "new" {
			continue
		}
		j := skipNewAttributes(s, skipWhitespace(s, i+1))
		if j < 0 || j >= s.Len() {
			continue
		}
		// a static class name (Ident, \-qualified, self/parent/static) or a
		// dynamic class reference (new $var, new $this->prop, new $a::$b)
		nt := s.At(j)
		if nt.Kind == token.Keyword && strings.ToLower(nt.Value) == "class" {
			// anonymous class: "new class extends X" -> "new class() extends X"
			// (ECS's psr12 config sets anonymous_class => true)
			if f.SkipAnonymousClass {
				changed = removeEmptyAnonymousClassParens(s, j) || changed
				continue
			}
			if nextSignificantValue(s, j) == "(" {
				continue // already "new class(...)"
			}
			s.InsertAt(j+1, token.Token{Kind: token.Punct, Value: "("})
			s.InsertAt(j+2, token.Token{Kind: token.Punct, Value: ")"})
			changed = true
			continue
		}
		if nt.Kind == token.Variable {
			k := consumeNewVarRef(s, j)
			if f.SkipNamedClass {
				changed = removeEmptyNamedClassParens(s, k-1) || changed
				continue
			}
			if nextSignificantValue(s, k-1) == "(" {
				continue // already has parentheses
			}
			s.InsertAt(k, token.Token{Kind: token.Punct, Value: "("})
			s.InsertAt(k+1, token.Token{Kind: token.Punct, Value: ")"})
			changed = true
			continue
		}
		isName := nt.Kind == token.Ident ||
			(nt.Kind == token.Punct && nt.Value == `\`) ||
			(nt.Kind == token.Keyword && isStaticRef(nt.Value))
		if !isName {
			continue // new (expr), ...
		}
		// consume the class reference (Ident / \ / self-parent-static)
		k := j
		for k < s.Len() {
			c := s.At(k)
			if c.Kind == token.Ident || (c.Kind == token.Punct && c.Value == `\`) ||
				(c.Kind == token.Keyword && isStaticRef(c.Value)) {
				k++
				continue
			}
			break
		}
		// a dynamic class name continues through "::member" / "[subscript]"
		// ("new static::$builder(...)"), so the "(" belongs to that call, not a
		// bare "new static" needing "()"
		k = consumeNewStaticTail(s, k)
		if f.SkipNamedClass {
			changed = removeEmptyNamedClassParens(s, k-1) || changed
			continue
		}
		if nextSignificantValue(s, k-1) == "(" {
			continue // already has parentheses
		}
		s.InsertAt(k, token.Token{Kind: token.Punct, Value: "("})
		s.InsertAt(k+1, token.Token{Kind: token.Punct, Value: ")"})
		changed = true
	}
	return changed
}

// removeEmptyNamedClassParens is ensureNoParenthesesAt for the class reference
// that ends at classEnd: it drops an empty "()", unless an object operator
// follows, and keeps the whitespace around it.
func removeEmptyNamedClassParens(s *tokens.Stream, classEnd int) bool {
	open := aliasNextMeaningful(s, classEnd)
	if !isPunctVal(s, open, "(") {
		return false
	}
	closeIdx := aliasNextMeaningful(s, open)
	if !isPunctVal(s, closeIdx, ")") {
		return false
	}
	if after := aliasNextMeaningful(s, closeIdx); isPunctVal(s, after, "->") || isPunctVal(s, after, "?->") {
		return false
	}
	for _, i := range []int{closeIdx, open} {
		s.RemoveAt(i)
		if i > 0 && i < s.Len() && s.Kind(i) == token.Whitespace && s.Kind(i-1) == token.Whitespace {
			s.SetValue(i-1, s.At(i-1).Value+s.At(i).Value)
			s.RemoveAt(i)
		}
	}
	return true
}

// removeEmptyAnonymousClassParens drops the "()" after the "class" keyword at
// classIdx, unless it has arguments or is followed by an object operator.
func removeEmptyAnonymousClassParens(s *tokens.Stream, classIdx int) bool {
	open := nextSignificantIndex(s, classIdx)
	if open < 0 || !isPunctVal(s, open, "(") {
		return false
	}
	closeIdx := nextSignificantIndex(s, open)
	if closeIdx < 0 || !isPunctVal(s, closeIdx, ")") {
		return false
	}
	if after := nextSignificantValue(s, closeIdx); after == "->" || after == "?->" {
		return false
	}
	s.RemoveAt(closeIdx)
	s.RemoveAt(open)
	if open < s.Len() && s.Kind(open) == token.Whitespace && s.Kind(open-1) == token.Whitespace {
		s.RemoveAt(open)
	}
	return true
}

// consumeNewStaticTail advances past the "::member" and "[subscript]" tail of a
// dynamic class name ("static::$builder", "self::$map[0]"), starting at k just
// after the leading name. It stops before a "(", leaving an existing call intact.
func consumeNewStaticTail(s *tokens.Stream, k int) int {
	for k < s.Len() {
		c := s.At(k)
		if c.Kind == token.Punct && c.Value == "::" {
			m := skipWhitespace(s, k+1)
			if m < s.Len() && (s.At(m).Kind == token.Ident || s.At(m).Kind == token.Variable) {
				k = m + 1
				continue
			}
			break
		}
		if c.Kind == token.Punct && c.Value == "[" {
			cl := s.MatchForward(k)
			if cl < 0 {
				break
			}
			k = cl + 1
			continue
		}
		break
	}
	return k
}

// consumeNewVarRef returns the index just past a dynamic class reference that
// starts with a variable at `start`: "$var", "$this->prop", "$a::$b", "$a[0]".
// It stops before a "(" so an existing constructor/method call is left intact.
func consumeNewVarRef(s *tokens.Stream, start int) int {
	k := start + 1 // past the initial variable
	for k < s.Len() {
		c := s.At(k)
		if c.Kind == token.Punct && (c.Value == "->" || c.Value == "?->" || c.Value == "::") {
			m := skipWhitespace(s, k+1)
			if m < s.Len() && (s.At(m).Kind == token.Ident || s.At(m).Kind == token.Variable) {
				k = m + 1
				continue
			}
			break
		}
		if c.Kind == token.Punct && c.Value == "[" {
			cl := s.MatchForward(k)
			if cl < 0 {
				break
			}
			k = cl + 1
			continue
		}
		break
	}
	return k
}

func isStaticRef(v string) bool {
	switch strings.ToLower(v) {
	case "self", "parent", "static":
		return true
	}
	return false
}

// PHP-CS-Fixer: https://github.com/PHP-CS-Fixer/PHP-CS-Fixer/blob/master/src/Fixer/Basic/SingleLineEmptyBodyFixer.php
//
// SingleLineEmptyBody collapses an empty class, function or closure body to "{}"
// on the declaration line ("function f()\n{\n}" -> "function f() {}", "class
// A\n{}" -> "class A {}").
type SingleLineEmptyBody struct{}

func (SingleLineEmptyBody) Name() string {
	return `PhpCsFixer\Fixer\Basic\SingleLineEmptyBodyFixer`
}

func (SingleLineEmptyBody) SourceURL() string {
	return "https://github.com/PHP-CS-Fixer/PHP-CS-Fixer/blob/master/src/Fixer/Basic/SingleLineEmptyBodyFixer.php"
}

// Fix follows applyFix: classy and function tokens right to left; an empty
// body (whitespace only, or already "{}") becomes "{}" one space after the
// declaration, unless a comment stands before its "{".
func (SingleLineEmptyBody) Fix(s *tokens.Stream) bool {
	version, before := s.Version(), s.Render()
	for index := s.Len() - 1; index > 0; index-- {
		if !cdIsClassy(s, index) && (!kwIs(s.At(index), "function") || slebIsFunctionImport(s, index)) {
			continue
		}
		open := nextPunctOfKind(s, index, "{", ";")
		if open < 0 || s.At(open).Value != "{" {
			continue
		}
		closeIdx := nextSignificantIndex(s, open)
		if closeIdx < 0 || !isPunctVal(s, closeIdx, "}") {
			continue
		}
		if closeIdx == open+2 {
			s.RemoveAt(open + 1)
		}
		if p := prevSignificantIndex(s, open); p >= 0 && isComment(s.At(p)) {
			continue
		}
		if s.At(open-1).Kind == token.Whitespace {
			s.SetValue(open-1, " ")
		} else {
			s.InsertAt(open, token.Token{Kind: token.Whitespace, Value: " "})
		}
	}
	return s.Version() != version && s.Render() != before
}

// slebIsFunctionImport reports whether the "function" at i is the one of
// "use function" (CT::T_FUNCTION_IMPORT).
func slebIsFunctionImport(s *tokens.Stream, i int) bool {
	p := sigPrev(s, i)
	return p >= 0 && kwIs(s.At(p), "use")
}
