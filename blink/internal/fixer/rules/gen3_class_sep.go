package rules

import (
	"slices"
	"strings"

	"github.com/ecsphp/ecs-src/blink/internal/fixer"
	"github.com/ecsphp/ecs-src/blink/internal/token"
	"github.com/ecsphp/ecs-src/blink/internal/tokens"
)

// class member kinds for the separation rule, mirroring PHP-CS-Fixer's element
// types (const|method|property|trait_import|case).
const (
	sepUnknown = iota
	sepConst
	sepMethod
	sepProperty
	sepTraitImport
	sepCase
)

// PHP-CS-Fixer: https://github.com/PHP-CS-Fixer/PHP-CS-Fixer/blob/master/src/Fixer/ClassNotation/ClassAttributesSeparationFixer.php
//
// ClassAttributesSeparation normalizes the blank lines between two consecutive
// top-level class members: by default one blank line between methods, properties,
// consts and enum cases (PHP-CS-Fixer defaults to none for cases); none between
// trait imports. It is conservative - see the caveats on Fix.
//
// elements mirrors the "elements" option (element -> one|none|only_if_meta); a
// nil value (the zero value) means the default map below. A member type absent
// from the map is left untouched, matching PHP-CS-Fixer.
type ClassAttributesSeparation struct {
	elements map[string]string
}

var classSepDefaultSpacing = map[string]string{
	"const": "one", "method": "one", "property": "one",
	"case": "one", "trait_import": "none",
}

func (f ClassAttributesSeparation) WithConfig(config map[string]any) fixer.Fixer {
	if raw, ok := config["elements"].(map[string]any); ok {
		m := make(map[string]string, len(raw))
		for k, v := range raw {
			if sv, ok := v.(string); ok {
				m[k] = sv
			}
		}
		f.elements = m
	}
	return f
}

// classSepTypeName maps a sep* member kind to its option element name.
func classSepTypeName(sepType int) string {
	switch sepType {
	case sepConst:
		return "const"
	case sepMethod:
		return "method"
	case sepProperty:
		return "property"
	case sepTraitImport:
		return "trait_import"
	case sepCase:
		return "case"
	}
	return ""
}

// classSepSpacingFor returns the configured spacing for a member kind and whether
// that kind is targeted at all.
func (f ClassAttributesSeparation) classSepSpacingFor(sepType int) (string, bool) {
	name := classSepTypeName(sepType)
	if name == "" {
		return "", false
	}
	if f.elements == nil {
		return classSepDefaultSpacing[name], true
	}
	sp, ok := f.elements[name]
	return sp, ok
}

func (ClassAttributesSeparation) Name() string {
	return `PhpCsFixer\Fixer\ClassNotation\ClassAttributesSeparationFixer`
}

func (ClassAttributesSeparation) SourceURL() string {
	return "https://github.com/PHP-CS-Fixer/PHP-CS-Fixer/blob/master/src/Fixer/ClassNotation/ClassAttributesSeparationFixer.php"
}

// Fix only ever ADJUSTS the newline count of the whitespace around classified
// members, inserting a newline where none separates a member from the docblock
// or attribute above it; it never removes or moves code. It covers three shapes
// and skips everything else:
//   - a member right below a docblock or an attribute: exactly one line break
//     between them, also for the first member;
//   - a plain whitespace gap (already spanning a line) between two members;
//   - a member whose leading trivia is only docblocks/attributes: the blank line
//     is placed above that block, leaving the block attached.
//
// Gaps that glue members on one line, contain plain comments, or hold a detached
// docblock are left untouched. The first member (after "{") is left to the
// blank-line-after-opening fixer; the last member keeps one line break to "}".
func (f ClassAttributesSeparation) Fix(s *tokens.Stream) bool {
	changed := false
	for i := 0; i < s.Len(); i++ {
		if s.At(i).Kind != token.Punct || s.At(i).Value != "{" {
			continue
		}
		kind, class := classifyBrace(s, i)
		if kind != braceClassLike {
			continue
		}
		// PHP-CS-Fixer takes the first "{" after "class" for the body, which is
		// in the arguments of "new class(...)" when they have one
		misread := hasBraceInClassArguments(s, i)
		if misread && phpMissesClassBody(s, class) {
			continue
		}
		starts := classMemberStarts(s, i)
		if len(starts) > 0 && !misread && f.fixLastMemberGap(s, starts[len(starts)-1]) {
			changed = true
		}
		// last member first, as PHP-CS-Fixer does: a newline inserted above a
		// member only moves the members below it
		for k, m := range slices.Backward(starts) {
			start, fixed := f.fixMetaLineBreak(s, m)
			if fixed {
				changed = true
			}
			if k > 0 && f.fixMemberGap(s, starts[k-1], start) {
				changed = true
			}
			if k == 0 && misread && f.fixGapAfterMisreadOpen(s, i, start) {
				changed = true
			}
		}
	}
	return changed
}

// fixMetaLineBreak leaves exactly one line break between the member at start and
// a docblock or attribute right above it, and returns the member's new start.
func (f ClassAttributesSeparation) fixMetaLineBreak(s *tokens.Stream, start int) (int, bool) {
	above := start - 1
	if above >= 0 && s.At(above).Kind == token.Whitespace {
		above--
	}
	if above < 0 || s.At(above).Kind != token.DocComment && s.At(above).Kind != token.AttributeEnd {
		return start, false
	}
	if _, ok := f.classSepSpacingFor(classSepMemberType(s, start)); !ok {
		return start, false
	}
	if above+1 == start {
		s.InsertAt(start, token.Token{Kind: token.Whitespace, Value: "\n"})
		return start + 1, true
	}
	return start, setNewlineCount(s, above+1, 1)
}

// fixMemberGap normalizes the whitespace separating the member at prevStart from
// the one at nextStart. Only whitespace values change, so token indices stay
// stable across calls. Returns whether it changed anything.
func (f ClassAttributesSeparation) fixMemberGap(s *tokens.Stream, prevStart, nextStart int) bool {
	prevEnd := memberSpanEnd(s, prevStart)
	if prevEnd < 0 || prevEnd >= nextStart {
		return false
	}
	prevEnd = withTrailingComment(s, prevStart, prevEnd)
	nextType := classSepMemberType(s, nextStart)
	if nextType == sepUnknown {
		return false
	}
	spacing, ok := f.classSepSpacingFor(nextType)
	if !ok {
		return false // member type not targeted by configuration
	}

	firstTrivia := -1
	wsCount, wsIdx := 0, -1
	for j := prevEnd + 1; j < nextStart; j++ {
		t := s.At(j)
		switch t.Kind {
		case token.Whitespace:
			wsCount++
			wsIdx = j
		case token.DocComment, token.Comment:
			// a docblock or a line/block comment leading the next member is its
			// trivia: the blank line goes above the block. A trailing comment on the
			// previous member's line is rejected by the guards below (its whitespace
			// has no newline), so it is still left alone.
			if firstTrivia < 0 {
				firstTrivia = j
			}
		case token.AttributeStart:
			// an attribute (#[...]) leading the next member is trivia too; skip its
			// inner tokens so the blank line goes above the whole attribute block
			if firstTrivia < 0 {
				firstTrivia = j
			}
			if end := s.AttributeEnd(j); end > j {
				j = end
			}
		default:
			return false
		}
	}

	if firstTrivia < 0 {
		// pure whitespace gap
		if wsCount != 1 || !hasNewline(s.At(wsIdx).Value) {
			return false
		}
		prevType := classSepMemberType(s, prevStart)
		return setNewlineCount(s, wsIdx, requiredNewlines(s, prevStart, prevType, nextType, spacing))
	}

	// docblock/attribute block leading the next member: blank line goes above it.
	// Require exactly one whitespace token (ws0) between prevEnd and the block, and
	// the block itself attached to nextStart as PHP-CS-Fixer's findCommentBlockStart
	// walks it: no blank line between its items (whatever an attribute holds), and
	// one line break right above nextStart.
	if firstTrivia != prevEnd+2 {
		return false
	}
	ws0 := prevEnd + 1
	if s.At(ws0).Kind != token.Whitespace || !hasNewline(s.At(ws0).Value) {
		return false
	}
	for j := firstTrivia; j < nextStart; j++ {
		t := s.At(j)
		switch t.Kind {
		case token.AttributeStart:
			if end := s.AttributeEnd(j); end > j {
				j = end
			}
		case token.Whitespace:
			if n := strings.Count(t.Value, "\n"); n > 1 || n == 0 && j == nextStart-1 {
				return false
			}
		}
	}
	return setNewlineCount(s, ws0, 2)
}

// fixLastMemberGap leaves exactly one line break between the last member and the
// class "}", as PHP-CS-Fixer's fixSpaceBelowClassElement does.
func (f ClassAttributesSeparation) fixLastMemberGap(s *tokens.Stream, m int) bool {
	end := memberSpanEnd(s, m)
	if end < 0 {
		return false
	}
	memberType := classSepMemberType(s, m)
	if _, ok := f.classSepSpacingFor(memberType); !ok {
		return false
	}
	// upstream's last element is then a promoted property, not targeted by default
	if memberType == sepMethod && hasPromotedProperty(s, m, end) {
		if _, ok := f.elements["promoted_property"]; !ok {
			return false
		}
	}

	end = withTrailingComment(s, m, end)

	// a class on one line is left alone: upstream also breaks its first member's
	// line there, which this fixer does not do
	ws := end + 1
	if ws+1 >= s.Len() || s.At(ws).Kind != token.Whitespace || !hasNewline(s.At(ws).Value) || !isPunctVal(s, ws+1, "}") {
		return false
	}
	return setNewlineCount(s, ws, 1)
}

// withTrailingComment returns the end of the member at m that ends at end: a
// member on one line takes the comments after it on that line.
func withTrailingComment(s *tokens.Stream, m, end int) int {
	for x := m + 1; x < end; x++ {
		if hasNewline(s.At(x).Value) {
			return end
		}
	}
	for end+1 < s.Len() {
		t := s.At(end + 1)
		if t.Kind != token.Whitespace && t.Kind != token.Comment || hasNewline(t.Value) {
			break
		}
		end++
	}
	if s.At(end).Kind == token.Whitespace {
		end--
	}
	return end
}

// hasBraceInClassArguments reports a "{" in the arguments of the "new class"
// whose body opens at brace.
func hasBraceInClassArguments(s *tokens.Stream, brace int) bool {
	for j := brace - 1; j >= 0; j-- {
		t := s.At(j)
		switch {
		case t.Kind == token.Punct && t.Value == ")":
			open := s.MatchBackward(j)
			if open < 0 {
				return false
			}
			for k := open + 1; k < j; k++ {
				if isBlockOpen(s, k) {
					return true
				}
			}
			j = open
		case t.Kind == token.Punct && (t.Value == ";" || t.Value == "{" || t.Value == "}"):
			return false
		case t.Kind == token.Keyword && strings.EqualFold(t.Value, "class"):
			return false
		}
	}
	return false
}

// isBlockOpen reports a "{" that is not the one of "$a->{$b}" or "${$a}".
func isBlockOpen(s *tokens.Stream, i int) bool {
	if !isPunctVal(s, i, "{") {
		return false
	}
	p := prevMeaningfulIndex(s, i)
	return p < 0 || !isLoneDollar(s.At(p)) && !isPunctVal(s, p, "->") && !isPunctVal(s, p, "?->") && !isPunctVal(s, p, "::")
}

func isClassKeyword(s *tokens.Stream, i int, words map[string]bool) bool {
	if s.Kind(i) != token.Keyword || !words[strings.ToLower(s.At(i).Value)] {
		return false
	}
	p := prevMeaningfulIndex(s, i)
	return !isPunctVal(s, p, "::") && !isPunctVal(s, p, "->") && !isPunctVal(s, p, "?->")
}

var anonymousClassKeyword = map[string]bool{"class": true}

// phpMissesClassBody: PHP-CS-Fixer looks for the members of a class from its
// keyword to the "}" of the first block. For a "new class(...)" that no other
// class is around, that block is in the arguments, and the class has no members
// to separate.
func phpMissesClassBody(s *tokens.Stream, class int) bool {
	var missed []int
	for i := 0; i < s.Len(); i++ {
		if isClassKeyword(s, i, classLikeKeywords) {
			i = classScanEnd(s, i, &missed)
		}
	}
	return slices.Contains(missed, class)
}

// classScanEnd returns where the search from the keyword of a class ends.
func classScanEnd(s *tokens.Stream, class int, missed *[]int) int {
	end := membersScanEnd(s, class, missed)
	if open := aliasNextMeaningful(s, class); isPunctVal(s, open, "(") {
		if closeIdx := s.MatchForward(open); closeIdx >= 0 && end < closeIdx {
			*missed = append(*missed, class)
		}
	}
	return end
}

// membersScanEnd returns where the search for members after from ends. The
// arguments of a "new class(...)" on the way are passed over, with the classes
// in them.
func membersScanEnd(s *tokens.Stream, from int, missed *[]int) int {
	depth := 0
	i := from + 1
	for ; i < s.Len(); i++ {
		switch {
		case isClassKeyword(s, i, anonymousClassKeyword):
			if open := aliasNextMeaningful(s, i); isPunctVal(s, open, "(") {
				i = argumentsScanEnd(s, open, missed)
			} else {
				i = membersScanEnd(s, i, missed)
			}
		case isBlockOpen(s, i):
			depth++
		case isPunctVal(s, i, "{"):
			if m := s.MatchForward(i); m >= 0 {
				i = m
			}
		case isPunctVal(s, i, "}"):
			depth--
			if depth == 0 {
				return i
			}
		}
	}
	return i
}

func argumentsScanEnd(s *tokens.Stream, open int, missed *[]int) int {
	depth := 1
	i := open + 1
	for ; i < s.Len(); i++ {
		switch {
		case isPunctVal(s, i, "("):
			depth++
		case isPunctVal(s, i, ")"):
			depth--
			if depth == 0 {
				return membersScanEnd(s, i, missed)
			}
		case isClassKeyword(s, i, anonymousClassKeyword):
			i = classScanEnd(s, i, missed)
		}
	}
	return i
}

// fixGapAfterMisreadOpen gives the first member of a body that PHP-CS-Fixer
// does not see open the gap it puts between two members.
func (f ClassAttributesSeparation) fixGapAfterMisreadOpen(s *tokens.Stream, open, start int) bool {
	spacing, ok := f.classSepSpacingFor(classSepMemberType(s, start))
	if !ok {
		return false
	}
	req := 0
	switch {
	case hasDocOrAttrAbove(s, start), spacing == "one":
		req = 2
	case spacing == "only_if_meta":
		req = 1
	default:
		return false
	}
	ws := open + 1
	if ws >= start || s.At(ws).Kind != token.Whitespace || !hasNewline(s.At(ws).Value) {
		return false
	}
	return setNewlineCount(s, ws, req)
}

// hasPromotedProperty reports whether the method at m is a "__construct" whose
// parameter list promotes a property.
func hasPromotedProperty(s *tokens.Stream, m, end int) bool {
	for x := m; x < end; x++ {
		t := s.At(x)
		if t.Kind == token.Keyword && strings.EqualFold(t.Value, "function") {
			name := skipWhitespace(s, x+1)
			if name >= end || s.At(name).Value != "__construct" {
				return false
			}
			open := skipWhitespace(s, name+1)
			if !isPunctVal(s, open, "(") {
				return false
			}
			closeIdx := s.MatchForward(open)
			for p := open + 1; p < closeIdx; p++ {
				if s.At(p).Kind == token.Keyword && memberModifiers[strings.ToLower(s.At(p).Value)] {
					return true
				}
			}
			return false
		}
	}
	return false
}

// requiredNewlines returns the number of newlines wanted in a plain whitespace
// gap above a member of nextType, following the configured spacing.
func requiredNewlines(s *tokens.Stream, prevStart, prevType, nextType int, spacing string) int {
	switch spacing {
	case "one":
		return 2
	case "only_if_meta":
		// no docblock/attribute directly above the next member in a plain gap
		return 1
	default: // "none"
		if prevType == nextType && !hasDocOrAttrAbove(s, prevStart) {
			return 1
		}
		return 2
	}
}

// classSepMemberType classifies the member starting at m as one of the sep*
// kinds, or sepUnknown when it cannot be told apart safely.
func classSepMemberType(s *tokens.Stream, m int) int {
	end := memberSpanEnd(s, m)
	if end < 0 {
		return sepUnknown
	}
	k := m
	for k <= end && s.At(k).Kind == token.Keyword && memberModifiers[strings.ToLower(s.At(k).Value)] {
		k = skipWhitespace(s, k+1)
	}
	if k > end {
		return sepUnknown
	}
	if s.At(k).Kind == token.Keyword {
		switch strings.ToLower(s.At(k).Value) {
		case "use":
			return sepTraitImport
		case "const":
			return sepConst
		case "function":
			return sepMethod
		case "case":
			return sepCase
		}
		// otherwise a keyword type ("array", "int", "string", ...) opens a typed
		// property; fall through to the variable scan below
	}
	for x := k; x <= end; x++ {
		t := s.At(x)
		if t.Kind == token.Punct {
			switch t.Value {
			case "(", "[", "{":
				if mm := s.MatchForward(x); mm > 0 {
					x = mm
					continue
				}
			}
		}
		if t.Kind == token.Variable {
			return sepProperty
		}
	}
	return sepUnknown
}

// hasDocOrAttrAbove reports whether the token directly above start (skipping
// whitespace) is a docblock or an attribute.
func hasDocOrAttrAbove(s *tokens.Stream, start int) bool {
	j := start - 1
	for j >= 0 && s.At(j).Kind == token.Whitespace {
		j--
	}
	if j < 0 {
		return false
	}
	return s.At(j).Kind == token.DocComment || s.AttributeStartOf(j) >= 0
}

// setNewlineCount makes the whitespace token at idx hold req newlines, as
// PHP-CS-Fixer's correctLineBreaks does: a token that already has req is left
// as it is (even a blank line holding spaces), a missing newline is prepended,
// and surplus line breaks are dropped from the start. Returns whether it
// changed the value.
func setNewlineCount(s *tokens.Stream, idx, req int) bool {
	v := s.At(idx).Value
	have := strings.Count(v, "\n")
	switch {
	case have == req:
		return false
	case have < req:
		s.SetValue(idx, strings.Repeat("\n", req-have)+v)
	default:
		s.SetValue(idx, dropLineBreaks(v, have-req))
	}
	return true
}

// dropLineBreaks removes the first n line breaks ("\r\n" or "\n") from v.
func dropLineBreaks(v string, n int) string {
	var b strings.Builder
	b.Grow(len(v))
	for i := 0; i < len(v); i++ {
		if n > 0 && v[i] == '\n' {
			n--
			continue
		}
		if n > 0 && v[i] == '\r' && i+1 < len(v) && v[i+1] == '\n' {
			n--
			i++
			continue
		}
		b.WriteByte(v[i])
	}
	return b.String()
}
