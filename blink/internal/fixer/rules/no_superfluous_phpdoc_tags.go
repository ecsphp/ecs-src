package rules

import (
	"regexp"
	"sort"
	"strings"

	"github.com/ecsphp/ecs-src/blink/internal/fixer"
	"github.com/ecsphp/ecs-src/blink/internal/token"
	"github.com/ecsphp/ecs-src/blink/internal/tokens"
)

// PHP-CS-Fixer: https://github.com/PHP-CS-Fixer/PHP-CS-Fixer/blob/master/src/Fixer/Phpdoc/NoSuperfluousPhpdocTagsFixer.php
//
// NoSuperfluousPhpdocTags removes a @param/@return tag that only repeats the
// function's native type declaration and carries no description. A tag whose
// phpdoc type is more specific than the native type (generics, array shapes,
// callable signatures) or that has a description is kept.
//
// The zero value matches blink's built-in behavior (equivalent to allow_mixed and
// allow_unused_params). WithConfig honors allow_mixed, allow_unused_params,
// allow_hidden_params and remove_inheritdoc.
type NoSuperfluousPhpdocTags struct {
	mixedIsSuperfluous      bool // allow_mixed=false: @param/@return mixed on an untyped element is superfluous
	unusedParamsSuperfluous bool // allow_unused_params=false: a @param not in the signature is superfluous
	removeInheritdoc        bool // remove_inheritdoc=true: drop standalone @inheritDoc lines
	allowHiddenParams       bool // keep a @param named inside a signature comment
}

func (NoSuperfluousPhpdocTags) Name() string {
	return `PhpCsFixer\Fixer\Phpdoc\NoSuperfluousPhpdocTagsFixer`
}

func (NoSuperfluousPhpdocTags) SourceURL() string {
	return "https://github.com/PHP-CS-Fixer/PHP-CS-Fixer/blob/master/src/Fixer/Phpdoc/NoSuperfluousPhpdocTagsFixer.php"
}

var (
	nspParamRe        = regexp.MustCompile(`(?i)^@param\s+(\S+)\s+(&?\.{0,3}\$[A-Za-z_][A-Za-z0-9_]*)\s*(.*)$`)
	nspUntypedParamRe = regexp.MustCompile(`(?i)^@param(?:\s+(&?\.{0,3}\$[A-Za-z_][A-Za-z0-9_]*)(?:\s+(.*))?)?\s*$`)
	nspReturnRe       = regexp.MustCompile(`(?i)^@return(?:\s+(\S+)\s*(.*))?\s*$`)
	// a type never starts with "$", except the self references $this, $self and $static
	nspVarRe = regexp.MustCompile(`(?i)^@var(?:\s+([^\s$]\S*|\$(?:this|self|static)\b\S*))?(?:\s+\$[A-Za-z_][A-Za-z0-9_]*)?(?:\s+(.*))?\s*$`)

	nspSelfTypeRe   = regexp.MustCompile(`(?i)^\$(?:this|self|static)$`)
	nspInheritDocRe = regexp.MustCompile(`(?i)^\{?@inheritdocs?\}?$`)

	// PHP-CS-Fixer's Line::containsATag() and the first half of containsUsefulContent()
	nspTagLineRe  = regexp.MustCompile(`\*\s*@`)
	nspTextLineRe = regexp.MustCompile(`\*\s*\S`)
)

func (f NoSuperfluousPhpdocTags) WithConfig(config map[string]any) fixer.Fixer {
	if v, ok := config["allow_mixed"].(bool); ok {
		f.mixedIsSuperfluous = !v
	}
	if v, ok := config["allow_unused_params"].(bool); ok {
		f.unusedParamsSuperfluous = !v
	}
	if v, ok := config["remove_inheritdoc"].(bool); ok {
		f.removeInheritdoc = v
	}
	if v, ok := config["allow_hidden_params"].(bool); ok {
		f.allowHiddenParams = v
	}
	return f
}

// IsCandidate rules out a file without the trigger: only docblocks are fixed.
func (NoSuperfluousPhpdocTags) IsCandidate(s *tokens.Stream) bool {
	return s.Index().HasKind(token.DocComment)
}

func (f NoSuperfluousPhpdocTags) Fix(s *tokens.Stream) bool {
	changed := false
	ctx := typeContext{imports: map[string]string{}}
	symbolEnd := -1
	for i := 0; i < s.Len(); i++ {
		if i == symbolEnd {
			ctx.currentSymbol = ""
			ctx.inTrait = false
			symbolEnd = -1
		}
		t := s.At(i)
		if t.Kind == token.Keyword {
			switch strings.ToLower(t.Value) {
			case "namespace":
				ctx.namespace = scanNamespace(s, i)
				continue
			case "use":
				if ctx.currentSymbol == "" {
					collectUseImports(s, i, ctx.imports)
				}
				continue
			case "class", "interface", "trait", "enum":
				if name, end := scanClassSymbol(s, i); name != "" {
					ctx.currentSymbol = name
					ctx.inTrait = strings.EqualFold(t.Value, "trait")
					symbolEnd = end
				}
				continue
			}
		}
		if t.Kind != token.DocComment {
			continue
		}
		d, ok := parseDoc(t.Value)
		if !ok {
			continue
		}
		docChanged := false
		if f.removeInheritdoc && nspRemoveInheritDoc(&d) {
			docChanged = true
		}
		emptied := false
		if sig, ok := signatureAfter(s, i); ok && f.filterSuperfluous(&d, sig, ctx) {
			docChanged = true
			// a one-line docblock losing its only tag ends up empty, which
			// PHP-CS-Fixer writes as "/**  */"
			emptied = d.single && (len(d.inner) == 0 || d.inner[0].content == "")
		}
		if docChanged {
			if emptied {
				s.SetValue(i, "/**  */")
			} else {
				s.SetValue(i, d.render())
			}
			changed = true
		}
	}
	return changed
}

// typeContext resolves class type names to fully-qualified names for comparison,
// mirroring PHP-CS-Fixer's namespace/use analysis. namespace and currentSymbol
// are lowercased; imports maps a lowercased short name to its lowercased FQCN.
type typeContext struct {
	namespace     string
	currentSymbol string
	inTrait       bool // PHP-CS-Fixer's SYMBOL_KINDS leave traits out: "self" stays "self" in one
	imports       map[string]string
}

// scanNamespace reads the namespace path starting at the "namespace" keyword,
// lowercased, up to ";" or "{".
func scanNamespace(s *tokens.Stream, kw int) string {
	var parts []string
	for k := kw + 1; k < s.Len(); k++ {
		t := s.At(k)
		if t.Kind == token.Whitespace {
			continue
		}
		if t.Kind == token.Ident || (t.Kind == token.Punct && t.Value == `\`) {
			parts = append(parts, t.Value)
			continue
		}
		break
	}
	return strings.ToLower(strings.Join(parts, ""))
}

// collectUseImports records the class imports of a "use" statement (short name ->
// FQCN, both lowercased). Closure "use (...)" and "use function"/"use const"
// imports are ignored. Group imports "use A\{B, C};" are skipped.
func collectUseImports(s *tokens.Stream, kw int, imports map[string]string) {
	first := nextSignificantIndex(s, kw)
	if first < 0 {
		return
	}
	if ft := s.At(first); ft.Kind == token.Punct && ft.Value == "(" {
		return // closure use
	}
	if ft := s.At(first); ft.Kind == token.Keyword {
		lv := strings.ToLower(ft.Value)
		if lv == "function" || lv == "const" {
			return
		}
	}
	var path []string
	var alias string
	inAlias := false
	flush := func() {
		if len(path) == 0 {
			return
		}
		fqcn := strings.ToLower(strings.TrimPrefix(strings.Join(path, ""), `\`))
		short := alias
		if short == "" {
			short = path[len(path)-1]
		}
		imports[strings.ToLower(short)] = fqcn
		path = nil
		alias = ""
		inAlias = false
	}
	for k := first; k < s.Len(); k++ {
		t := s.At(k)
		if t.Kind == token.Whitespace {
			continue
		}
		if t.Kind == token.Keyword && strings.ToLower(t.Value) == "as" {
			inAlias = true
			continue
		}
		if t.Kind == token.Ident {
			if inAlias {
				alias = t.Value
			} else {
				path = append(path, t.Value)
			}
			continue
		}
		if t.Kind == token.Punct {
			switch t.Value {
			case `\`:
				if !inAlias {
					path = append(path, t.Value)
				}
			case ",":
				flush()
			case "{":
				return // group import, unsupported
			case ";":
				flush()
				return
			}
			continue
		}
		break
	}
	flush()
}

// scanClassSymbol returns the lowercased name of a class/interface/trait/enum
// declared at kw and the index of its body's closing brace. It returns "" for an
// anonymous class or a "::class" magic constant.
func scanClassSymbol(s *tokens.Stream, kw int) (string, int) {
	if p := prevSignificantIndex(s, kw); p >= 0 && s.At(p).Kind == token.Punct && s.At(p).Value == "::" {
		return "", -1
	}
	name := nextSignificantIndex(s, kw)
	if name < 0 || s.At(name).Kind != token.Ident {
		return "", -1
	}
	for k := name + 1; k < s.Len(); k++ {
		t := s.At(k)
		if t.Kind == token.Punct && t.Value == "{" {
			end := s.MatchForward(k)
			if end < 0 {
				return "", -1
			}
			return strings.ToLower(s.At(name).Value), end
		}
		if t.Kind == token.Punct && t.Value == ";" {
			return "", -1
		}
	}
	return "", -1
}

// nspRemoveInheritDoc drops inner lines that are a standalone @inheritDoc /
// @inheritDocs tag (bare or inline braces), reporting whether anything changed.
// It mirrors PHP-CS-Fixer's removeSuperfluousInheritDoc regex: the tag is only
// dropped when it is bounded by the comment start or a tag before it and by a
// tag or the comment end after it (blank lines aside), so an @inheritDoc mixed
// with a real description is left in place.
func nspRemoveInheritDoc(d *docblock) bool {
	var drops []int
	for i, l := range d.inner {
		if nspInheritDocRe.MatchString(strings.TrimSpace(l.content)) &&
			nspInheritDocBounded(d.inner, i, -1) && nspInheritDocBounded(d.inner, i, 1) {
			drops = append(drops, i)
		}
	}
	// PHP-CS-Fixer takes the tag out and leaves its line blank
	for _, i := range drops {
		d.inner[i].content = ""
	}
	return len(drops) > 0
}

// nspInheritDocBounded reports whether the inner line before (step -1) or after
// (step +1) idx is absent (comment start/end) or a tag, skipping blank lines.
func nspInheritDocBounded(inner []docLine, idx, step int) bool {
	for j := idx + step; j >= 0 && j < len(inner); j += step {
		content := strings.TrimSpace(inner[j].content)
		if content == "" {
			continue
		}
		// PHP-CS-Fixer wants a tag before it, and a tag that starts the line after it
		if step < 0 {
			return strings.Contains(content[:len(content)-1], "@")
		}
		return strings.HasPrefix(content, "@")
	}
	return true
}

type funcSig struct {
	params  map[string]string // $var name (without $) -> raw native type text ("" if none)
	hidden  map[string]bool   // param names appearing only in signature comments
	ret     string            // raw native return type text ("" if none)
	hasRet  bool
	varType string // raw native type text of a documented property
	hasVar  bool   // the docblock documents a property
}

// signatureAfter finds the function declaration a docblock at index i documents
// and extracts its parameter and return types.
func signatureAfter(s *tokens.Stream, doc int) (funcSig, bool) {
	// Walk forward across whitespace, attributes (#[...]) and modifier keywords to
	// the "function" keyword.
	sawModifier := false
	j := doc + 1
	for j < s.Len() {
		t := s.At(j)
		switch t.Kind {
		case token.Whitespace, token.Comment, token.DocComment:
			j++
			continue
		case token.AttributeStart:
			if end := s.AttributeEnd(j); end > j {
				j = end + 1
				continue
			}
			return funcSig{}, false
		case token.Keyword:
			lv := strings.ToLower(t.Value)
			if lv == "function" {
				return parseSignature(s, j)
			}
			if lv == "const" {
				return funcSig{}, false
			}
			// PHP-CS-Fixer reads a promoting visibility as
			// CT::T_CONSTRUCTOR_PROPERTY_PROMOTION_*, not as a modifier
			if visibilityModifiers[lv] && inConstructorParams(s, j) {
				return funcSig{}, false
			}
			// nor is "var": MODIFIER_KINDS leaves T_VAR out
			if lv == "var" {
				return funcSig{}, false
			}
			if isFuncModifier(lv) || lv == "readonly" || isSetVisibility(lv) {
				sawModifier = true
				j++
				continue
			}
			// a typed property whose type is a reserved word (e.g. "array")
			return parseProperty(s, j)
		case token.Ident, token.Punct:
			// a property: "Foo $x", "?Foo $x", "\Foo\Bar $x"
			return parseProperty(s, j)
		case token.Variable:
			// a bare variable with no preceding modifier/type is an expression
			// statement (e.g. "$this->foo()"), not a property declaration
			if !sawModifier {
				return funcSig{}, false
			}
			return parseProperty(s, j)
		default:
			return funcSig{}, false
		}
	}
	return funcSig{}, false
}

// parseProperty reads the native type of a property declaration starting at the
// first type (or variable) token, for validating a documenting @var tag.
func parseProperty(s *tokens.Stream, start int) (funcSig, bool) {
	var typeToks []string
	for k := start; k < s.Len(); k++ {
		t := s.At(k)
		switch t.Kind {
		case token.Whitespace, token.Comment:
			continue
		case token.Variable:
			return funcSig{hasVar: true, varType: strings.Join(typeToks, "")}, true
		case token.Ident:
			typeToks = append(typeToks, t.Value)
		case token.Keyword:
			// PHP-CS-Fixer reads no other reserved word as a type, so the docblock
			// before "return $x;" or a callable parameter documents nothing
			if !strings.EqualFold(t.Value, "array") {
				return funcSig{}, false
			}
			typeToks = append(typeToks, t.Value)
		case token.Punct:
			if t.Value == "?" || t.Value == "|" || t.Value == "&" || t.Value == `\` {
				typeToks = append(typeToks, t.Value)
				continue
			}
			return funcSig{}, false
		default:
			return funcSig{}, false
		}
	}
	return funcSig{}, false
}

// inConstructorParams reports whether index i sits in the parameter list of a
// "function __construct(".
func inConstructorParams(s *tokens.Stream, i int) bool {
	open := enclosingFuncParamOpen(s, i)
	if open < 0 {
		return false
	}
	name := prevMeaningfulIndex(s, open)
	return name >= 0 && strings.EqualFold(s.At(name).Value, "__construct")
}

func isFuncModifier(v string) bool {
	switch v {
	case "public", "private", "protected", "static", "final", "abstract":
		return true
	}
	return false
}

// parseSignature parses "(...)" params and an optional ": returnType" starting at
// the "function" keyword index.
func parseSignature(s *tokens.Stream, fn int) (funcSig, bool) {
	open := nextSignificantIndex(s, fn)
	// skip an optional function name and the "&" of a by-ref function
	for open >= 0 && s.At(open).Kind != token.Punct {
		open = nextSignificantIndex(s, open)
	}
	if open < 0 || s.At(open).Value == "&" {
		open = nextSignificantIndex(s, open)
	}
	if open < 0 || s.At(open).Kind != token.Punct || s.At(open).Value != "(" {
		return funcSig{}, false
	}
	close := s.MatchForward(open)
	if close < 0 {
		return funcSig{}, false
	}
	sig := funcSig{params: map[string]string{}, hidden: map[string]bool{}}
	parseParams(s, open, close, &sig)

	// return type: ": type ..." up to "{" or ";"
	c := nextSignificantIndex(s, close)
	if c >= 0 && s.At(c).Kind == token.Punct && s.At(c).Value == ":" {
		var parts []string
		for k := c + 1; k < s.Len(); k++ {
			t := s.At(k)
			if t.Kind == token.Whitespace {
				continue
			}
			if t.Kind == token.Punct && (t.Value == "{" || t.Value == ";") {
				break
			}
			parts = append(parts, t.Value)
		}
		sig.ret = strings.Join(parts, "")
		sig.hasRet = true
	}
	return sig, true
}

// parseParams collects each parameter's variable name and native type between the
// parameter-list parentheses.
func parseParams(s *tokens.Stream, open, close int, sig *funcSig) {
	var typeToks []string
	var varName string
	depth := 0
	inDefault := false
	nullDefault := false
	flush := func() {
		if varName != "" {
			native := strings.Join(typeToks, "")
			// PHP-CS-Fixer reads a typed parameter defaulting to null as nullable,
			// even when its type already holds null; a by-reference "&" is no type
			if nullDefault && !strings.HasPrefix(native, "?") && strings.Trim(native, "&") != "" {
				native += "|null"
			}
			sig.params[varName] = native
		}
		typeToks = nil
		varName = ""
		inDefault = false
		nullDefault = false
	}
	for k := open + 1; k < close; k++ {
		t := s.At(k)
		if t.Kind == token.AttributeStart {
			if end := s.AttributeEnd(k); end >= 0 {
				k = end // a param attribute ("#[\SensitiveParameter] array $x") is not its type
			}
			continue
		}
		if t.Kind == token.Whitespace || t.Kind == token.Comment || t.Kind == token.DocComment {
			if t.Kind == token.Comment || t.Kind == token.DocComment {
				for _, name := range nspCommentParamNames(t.Value) {
					sig.hidden[name] = true
				}
			}
			continue
		}
		if t.Kind == token.Punct {
			switch t.Value {
			case "(", "[", "{":
				depth++
			case ")", "]", "}":
				depth--
			case ",":
				if depth == 0 {
					flush()
					continue
				}
			case "=":
				if depth == 0 {
					inDefault = true
					d := nextMeaningfulIndex(s, k)
					nullDefault = d >= 0 && s.At(d).Kind == token.Ident && strings.EqualFold(s.At(d).Value, "null")
					continue
				}
			}
			if !inDefault && depth == 0 && (t.Value == "?" || t.Value == "|" || t.Value == "&" || t.Value == `\`) {
				typeToks = append(typeToks, t.Value)
			}
			continue
		}
		if inDefault {
			continue
		}
		switch t.Kind {
		case token.Variable:
			if depth == 0 {
				varName = strings.TrimPrefix(t.Value, "$")
			}
		case token.Ident, token.Keyword:
			if depth == 0 && !isParamModifier(strings.ToLower(t.Value)) {
				typeToks = append(typeToks, t.Value)
			}
		}
	}
	flush()
}

func isParamModifier(v string) bool {
	switch v {
	case "public", "private", "protected", "readonly",
		"public(set)", "protected(set)", "private(set)":
		return true
	}
	return false
}

// filterSuperfluous drops @param/@return lines made redundant by sig. Reports
// whether anything was removed.
func (f NoSuperfluousPhpdocTags) filterSuperfluous(d *docblock, sig funcSig, ctx typeContext) bool {
	unused := make([]bool, len(d.inner))
	for _, a := range f.unusedParams(d, sig) {
		for i := a.start; i <= a.end; i++ {
			unused[i] = true
		}
	}
	kept := make([]docLine, 0, len(d.inner))
	removed := false
	for idx := 0; idx < len(d.inner); idx++ {
		l := d.inner[idx]
		content := strings.TrimLeft(l.content, " ")
		if unused[idx] {
			removed = true
			continue
		}
		if drop, ok := f.superfluousTag(content, sig, ctx); ok && drop && !hasContinuation(d, idx) {
			removed = true
			continue
		}
		kept = append(kept, l)
	}
	if removed {
		d.inner = kept
	}
	return removed
}

// unusedParams returns the @param annotations whose variable the signature
// lacks; PHP-CS-Fixer drops them with their description.
func (f NoSuperfluousPhpdocTags) unusedParams(d *docblock, sig funcSig) []docAnnotation {
	if !f.unusedParamsSuperfluous || sig.hasVar || d.single {
		return nil
	}
	var unused []docAnnotation
	for _, a := range innerAnnotations(d) {
		name, ok := nspParamVariable(d.inner[a.start].prefix + d.inner[a.start].content)
		if !ok {
			continue
		}
		if _, known := sig.params[name]; known || (f.allowHiddenParams && sig.hidden[name]) {
			continue
		}
		unused = append(unused, a)
	}
	return unused
}

// nspParamVariable is Annotation::getVariableName of a @param line, without "$".
func nspParamVariable(line string) (string, bool) {
	if docTagName(line) != "param" {
		return "", false
	}
	at := strings.IndexByte(line, '@')
	i := at + len("@param")
	if i >= len(line) || !isDocSpace(line[i]) {
		return "", false
	}
	if _, end, ok := docTypesRange(line, "param"); ok {
		i = end
	}
	skip := func() {
		for i < len(line) && isDocSpace(line[i]) {
			i++
		}
	}
	skip()
	if i < len(line) && line[i] == '&' {
		i++
		skip()
	}
	if strings.HasPrefix(line[i:], "...") {
		i += 3
		skip()
	}
	if i >= len(line) || line[i] != '$' {
		return "", false
	}
	j := i + 1
	for j < len(line) && isIdentByte(line[j]) {
		j++
	}
	if j == i+1 {
		return "", false
	}
	return line[i+1 : j], true
}

func isDocSpace(c byte) bool {
	return c == ' ' || c == '\t' || c == '\n' || c == '\r'
}

// hasContinuation reports whether the tag line at idx is followed by a
// description, which keeps it: a non-tag text line, also after one blank line
// or on the closing line, as in DocBlock::findAnnotationLength().
func hasContinuation(d *docblock, idx int) bool {
	line := func(i int) (string, bool) {
		if i < len(d.inner) {
			return d.inner[i].prefix + d.inner[i].content, true
		}
		return d.close, i == len(d.inner) && !d.single
	}
	next, ok := line(idx + 1)
	if ok && !nspTagLineRe.MatchString(next) && !nspHasText(next) {
		next, ok = line(idx + 2)
	}
	return ok && !nspTagLineRe.MatchString(next) && nspHasText(next)
}

// nspHasText mirrors PHP-CS-Fixer's Line::containsUsefulContent(): the line holds
// more than "*", "/" and whitespace.
func nspHasText(line string) bool {
	return nspTextLineRe.MatchString(line) && strings.ContainsFunc(line, func(r rune) bool {
		return !strings.ContainsRune("*/ \t\n\r\x00\x0b", r)
	})
}

// superfluousTag reports whether a @param/@return line is redundant given sig.
func (f NoSuperfluousPhpdocTags) superfluousTag(content string, sig funcSig, ctx typeContext) (bool, bool) {
	if sig.hasVar {
		// a property docblock (promoted constructor parameters included): only its
		// @var is checked, like PHP-CS-Fixer's fixPropertyDocBlock
		if m := nspVarRe.FindStringSubmatch(content); m != nil {
			phpType, desc := m[1], strings.TrimSpace(m[2])
			if desc != "" {
				return false, true
			}
			return f.typeIsSuperfluous(phpType, sig.varType, ctx), true
		}
		return false, false
	}
	m := nspParamRe.FindStringSubmatch(content)
	if m == nil {
		if u := nspUntypedParamRe.FindStringSubmatch(content); u != nil {
			m = []string{u[0], "", u[1], u[2]}
			// PHP-CS-Fixer reads a lone "@param $self" as the type $self of $self
			if nspSelfTypeRe.MatchString(u[1]) {
				m[1] = u[1]
			}
		}
	}
	if m != nil {
		phpType, name, desc := m[1], m[2], strings.TrimSpace(m[3])
		if desc != "" {
			return false, true
		}
		if name == "" {
			return true, true // a bare @param, which documents nothing
		}
		varName := name[strings.IndexByte(name, '$')+1:]
		native, ok := sig.params[varName]
		if !ok {
			// param not in signature
			if !f.unusedParamsSuperfluous {
				return false, true
			}
			if f.allowHiddenParams && sig.hidden[varName] {
				return false, true
			}
			return true, true
		}
		return f.typeIsSuperfluous(phpType, native, ctx), true
	}
	if m := nspReturnRe.FindStringSubmatch(content); m != nil {
		phpType, desc := m[1], strings.TrimSpace(m[2])
		if desc != "" {
			return false, true
		}
		return f.typeIsSuperfluous(phpType, sig.ret, ctx), true
	}
	return false, false
}

// typeIsSuperfluous reports whether a phpdoc type adds nothing over the native
// type: there is none, or it normalizes to the native type, also once null is
// added to it (phpstan reads the null from the native type), and is not more
// specific (no generics/shapes/callable signatures). On an untyped element only
// a "mixed" tag can be superfluous, and only when allow_mixed is off
// (mixedIsSuperfluous).
func (f NoSuperfluousPhpdocTags) typeIsSuperfluous(phpType, native string, ctx typeContext) bool {
	if phpType == "" {
		return true
	}
	if strings.ContainsAny(phpType, "<{(") || nspHasEmptyMember(phpType) {
		return false
	}
	if native == "" {
		return f.mixedIsSuperfluous && ctx.normalize(phpType) == "mixed"
	}
	want := ctx.normalize(native)
	return ctx.normalize(phpType) == want || ctx.normalize(phpType+"|null") == want
}

// nspHasEmptyMember reports whether a union or intersection lacks a member, as
// "string|" or "?" do: PHP-CS-Fixer reads no type there, only a description.
func nspHasEmptyMember(t string) bool {
	for m := range strings.SplitSeq(strings.ReplaceAll(strings.TrimPrefix(t, "?"), "&", "|"), "|") {
		if m == "" {
			return true
		}
	}
	return false
}

// normalize canonicalizes a type for comparison: "?T" is expanded to "T|null",
// union/intersection members are each resolved to a comparable name
// (namespace-aware for class types), then sorted. Duplicates stay, as in
// PHP-CS-Fixer, so "string|string" is not "string".
func (ctx typeContext) normalize(t string) string {
	t = strings.TrimSpace(t)
	if t == "" {
		return ""
	}
	nullable := strings.HasPrefix(t, "?")
	t = strings.TrimPrefix(t, "?")
	seps := func(r rune) bool { return r == '|' || r == '&' }
	var out []string
	for _, m := range strings.FieldsFunc(t, seps) {
		if r := ctx.resolve(m); r != "" {
			out = append(out, r)
		}
	}
	if nullable {
		out = append(out, "null")
	}
	sort.Strings(out)
	return strings.Join(out, "|")
}

// resolve maps one type member to a comparable name, mirroring PHP-CS-Fixer's
// toComparableNames: "self" becomes the current class, an imported short name
// becomes its FQCN, a leading "\" is stripped, and an unqualified non-reserved
// class name is prefixed with the current namespace. Reserved/scalar types are
// only lowercased, so they stay comparable as before.
func (ctx typeContext) resolve(member string) string {
	member = strings.TrimSpace(member)
	name := strings.ToLower(member)
	if name == "" {
		return ""
	}
	// PHP-CS-Fixer maps "self" to the class before lowercasing, so not "SELF"
	if member == "self" && ctx.currentSymbol != "" && !ctx.inTrait {
		name = ctx.currentSymbol
	}
	if fqcn, ok := ctx.imports[name]; ok {
		return fqcn
	}
	if rest, ok := strings.CutPrefix(name, `\`); ok {
		return rest
	}
	if ctx.namespace != "" && !nspReservedTypes[name] {
		return ctx.namespace + `\` + name
	}
	return name
}

// nspReservedTypes are the built-in/reserved type names that are never namespace
// qualified (PHP-CS-Fixer's TypeAnalysis::RESERVED_TYPES).
var nspReservedTypes = map[string]bool{
	"array": true, "bool": true, "callable": true, "false": true, "float": true,
	"int": true, "iterable": true, "list": true, "mixed": true, "never": true,
	"null": true, "object": true, "parent": true, "resource": true, "self": true,
	"static": true, "string": true, "true": true, "void": true,
}

var nspVarNameRe = regexp.MustCompile(`\$[A-Za-z_][A-Za-z0-9_]*`)

// nspCommentParamNames extracts variable names from a comment inside the parameter
// list, mirroring the "hidden params" the fixer virtualises for allow_hidden_params.
func nspCommentParamNames(v string) []string {
	matches := nspVarNameRe.FindAllString(v, -1)
	out := make([]string, 0, len(matches))
	for _, m := range matches {
		out = append(out, m[1:])
	}
	return out
}
