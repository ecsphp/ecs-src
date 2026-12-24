package config

import (
	"encoding/json"
	"fmt"
	"os"
	"runtime"
	"slices"
	"sort"
	"strings"

	"github.com/ecsphp/ecs-src/blink/internal/fixer"
	"github.com/ecsphp/ecs-src/blink/internal/fixer/rules"
)

// Blink mode: ECS dumps its resolved ecs.php configuration to JSON (paths, rules,
// skips) with `ecs dump-config`, and blink consumes it here. Every blink fixer
// is named by its PHP-CS-Fixer FQCN, which is exactly the class ECS reports, so
// the rules map by name without a translation table.

// ecsConfiguredRule is one ECS sniff or fixer: a fully qualified class name and
// its configuration, decoded and as dumped (for fixers that need its key order).
type ecsConfiguredRule struct {
	Class     string          `json:"class"`
	Config    map[string]any  `json:"config"`
	RawConfig json.RawMessage `json:"-"`
}

func (r *ecsConfiguredRule) UnmarshalJSON(data []byte) error {
	var raw struct {
		Class  string          `json:"class"`
		Config json.RawMessage `json:"config"`
	}
	if err := json.Unmarshal(data, &raw); err != nil {
		return err
	}
	*r = ecsConfiguredRule{Class: raw.Class, RawConfig: raw.Config}
	if len(raw.Config) == 0 {
		return nil
	}
	return json.Unmarshal(raw.Config, &r.Config)
}

// ecsSkip is one ECS skip entry: a path to exclude, a rule to disable, or a rule
// disabled only on some paths.
type ecsSkip struct {
	Path  string   `json:"path"`
	Class string   `json:"class"`
	Paths []string `json:"paths"`
}

// ecsFile is the on-disk shape of `ecs dump-config` output.
type ecsFile struct {
	PHPVersion string              `json:"php_version"`
	Indent     string              `json:"indent"`
	Paths      []string            `json:"paths"`
	Rules      []ecsConfiguredRule `json:"rules"`
	Skips      []ecsSkip           `json:"skips"`
}

// ECSResolution reports how an ECS config mapped onto blink, so a blink run is
// never silently narrower than the config it stands in for.
type ECSResolution struct {
	// Total is the number of distinct ECS rule classes in the config. ECS sets
	// overlap, so the same class is often configured more than once; counting
	// raw entries would make a fully mapped config look narrower than it is.
	Total int
	// Mapped is the number of distinct rules resolved to a blink fixer.
	Mapped int
	// Unsupported are rule classes blink has no fixer for.
	Unsupported []string
	// ConfigIgnored are mapped rules that carried configuration; blink applies
	// its built-in behaviour for the fixer rather than the ECS options.
	ConfigIgnored []string
	// PerPathSkips are the rules skipped only on some paths (class-on-path
	// skips); blink disables each one on its paths, as ECS does.
	PerPathSkips []string
}

// conflictingCheckerGroups are checker pairs that do the opposite of each other
// (e.g. Yoda vs no-Yoda). A config that loads both is contradictory, so blink
// rejects it, mirroring ECS's ConflictingCheckersCompilerPass. Classes are named
// exactly as ECS reports them in the dump-config "class" field.
var conflictingCheckerGroups = [][]string{
	{`Symplify\CodingStandard\Fixer\Spacing\StandaloneLineConstructorParamFixer`, `Symplify\CodingStandard\Fixer\Spacing\StandaloneLinePromotedPropertyFixer`},
	{`SlevomatCodingStandard\Sniffs\ControlStructures\DisallowYodaComparisonSniff`, `PhpCsFixer\Fixer\ControlStructure\YodaStyleFixer`},
	{`PHP_CodeSniffer\Standards\Generic\Sniffs\PHP\LowerCaseConstantSniff`, `PHP_CodeSniffer\Standards\Generic\Sniffs\PHP\UpperCaseConstantSniff`},
	{`PhpCsFixer\Fixer\Casing\ConstantCaseFixer`, `PHP_CodeSniffer\Standards\Generic\Sniffs\PHP\UpperCaseConstantSniff`},
	{`SlevomatCodingStandard\Sniffs\TypeHints\DeclareStrictTypesSniff`, `PhpCsFixer\Fixer\LanguageConstruct\DeclareEqualNormalizeFixer`},
	{`SlevomatCodingStandard\Sniffs\TypeHints\DeclareStrictTypesSniff`, `PhpCsFixer\Fixer\PhpTag\BlankLineAfterOpeningTagFixer`},
	{`PHP_CodeSniffer\Standards\PSR12\Sniffs\Files\FileHeaderSniff`, `PhpCsFixer\Fixer\Phpdoc\NoBlankLinesAfterPhpdocFixer`},
	{`PHP_CodeSniffer\Standards\PSR2\Sniffs\Files\EndFileNewlineSniff`, `PHP_CodeSniffer\Standards\Generic\Sniffs\Files\EndFileNoNewlineSniff`},
	{`PHP_CodeSniffer\Standards\Generic\Sniffs\Files\EndFileNewlineSniff`, `PHP_CodeSniffer\Standards\Generic\Sniffs\Files\EndFileNoNewlineSniff`},
	{`PHP_CodeSniffer\Standards\Generic\Sniffs\WhiteSpace\DisallowTabIndentSniff`, `PHP_CodeSniffer\Standards\Generic\Sniffs\WhiteSpace\DisallowSpaceIndentSniff`},
}

// checkConflictingCheckers rejects a config that loads both halves of any
// conflicting group, mirroring ECS's ConflictingCheckersCompilerPass. A class
// disabled via skip is not loaded and so does not count.
func checkConflictingCheckers(f ecsFile, skippedClasses map[string]bool) error {
	active := map[string]bool{}
	for _, rule := range f.Rules {
		if !skippedClasses[rule.Class] {
			active[rule.Class] = true
		}
	}
	for _, group := range conflictingCheckerGroups {
		both := true
		for _, class := range group {
			if !active[class] {
				both = false
				break
			}
		}
		if both {
			return fmt.Errorf(
				`checkers "%s" and "%s" mutually exclude each other; use only one of them or exclude the unwanted one with ->withSkip(...)`,
				group[0], group[1],
			)
		}
	}
	return nil
}

// LoadECS reads an `ecs dump-config` JSON file and resolves it to a blink
// config, returning a report of what could not be mapped.
func LoadECS(path string) (*Config, *ECSResolution, error) {
	data, err := os.ReadFile(path)
	if err != nil {
		return nil, nil, err
	}

	var f ecsFile
	if err := json.Unmarshal(data, &f); err != nil {
		return nil, nil, fmt.Errorf("ECS config %s: %w", path, err)
	}

	return resolveECS(f)
}

// resolveECS turns an ECS dump-config into a Config plus a mapping report.
func resolveECS(f ecsFile) (*Config, *ECSResolution, error) {
	switch f.Indent {
	case "", "    ", "  ", "\t":
	default:
		return nil, nil, fmt.Errorf("unsupported indent %q; use four spaces, two spaces or a tab", f.Indent)
	}
	config := &Config{Paths: f.Paths, Jobs: runtime.NumCPU(), Indent: f.Indent}
	if len(config.Paths) == 0 {
		config.Paths = []string{"."}
	}

	distinctClasses := map[string]bool{}
	for _, rule := range f.Rules {
		distinctClasses[rule.Class] = true
	}
	resolution := &ECSResolution{Total: len(distinctClasses)}

	skippedClasses := map[string]bool{}
	// skip paths per configured class: ECS's SkipSkipper matches a skip
	// against the checker it built from that class, not against its successor
	classSkips := map[string][]string{}
	for _, skip := range f.Skips {
		switch {
		// no path list skips the class everywhere; an empty list skips nothing
		case skip.Class != "" && skip.Path == "" && skip.Paths == nil:
			skippedClasses[skip.Class] = true
		case skip.Class != "":
			// A rule disabled only on some paths: skip that rule on those paths,
			// mirroring ECS, instead of dropping it project-wide.
			paths := classSkips[skip.Class]
			if skip.Path != "" {
				paths = append(paths, skip.Path)
			}
			classSkips[skip.Class] = append(paths, skip.Paths...)
			resolution.PerPathSkips = append(resolution.PerPathSkips, skip.Class)
		default:
			if skip.Path != "" {
				config.Skip = append(config.Skip, skip.Path)
			}
			config.Skip = append(config.Skip, skip.Paths...)
		}
	}

	if err := checkConflictingCheckers(f, skippedClasses); err != nil {
		return nil, nil, err
	}

	seen := map[string]bool{}
	// configured classes per resolved fixer, in config order
	classesByFixer := map[string][]string{}
	// where the config lists each fixer, by its key
	places := map[string][]int{}
	ruleOf := map[string]int{}
	for index, rule := range f.Rules {
		if skippedClasses[rule.Class] {
			continue
		}

		resolved, ok := rules.ByName(rule.Class)
		if !ok {
			resolution.Unsupported = append(resolution.Unsupported, rule.Class)
			continue
		}
		if !slices.Contains(classesByFixer[resolved.Name()], rule.Class) {
			classesByFixer[resolved.Name()] = append(classesByFixer[resolved.Name()], rule.Class)
		}

		options, rawOptions := rule.Config, rule.RawConfig
		// a deprecated class that configures its successor its own way keeps
		// that configuration: it runs beside the successor, as in PHP-CS-Fixer
		key := resolved.Name()
		if translated, ok := rules.DeprecatedOptions(rule.Class, rule.Config); ok {
			options, rawOptions = translated, nil
			key = rule.Class
		}

		if len(options) > 0 {
			if configurable, ok := resolved.(fixer.RawConfigurableFixer); ok && len(rawOptions) > 0 {
				resolved = configurable.WithRawConfig(rawOptions)
			} else if configurable, ok := resolved.(fixer.ConfigurableFixer); ok {
				resolved = configurable.WithConfig(options)
			} else {
				resolution.ConfigIgnored = append(resolution.ConfigIgnored, rule.Class)
			}
		}

		// a deprecated class sharing its successor's options collapses into
		// the successor, so the one fixer is not added twice
		if !seen[key] {
			seen[key] = true
			resolution.Mapped++
			ruleOf[key] = len(config.Rules)
			config.Rules = append(config.Rules, resolved)
		}
		places[key] = append(places[key], index)
	}

	// a fixer is skipped on a path only when every class configured for it is
	// skipped there; one class without a per-path skip keeps it on everywhere
	for name, classes := range classesByFixer {
		groups := make([][]string, 0, len(classes))
		for _, class := range classes {
			paths, ok := classSkips[class]
			if !ok {
				groups = nil
				break
			}
			groups = append(groups, paths)
		}
		if groups == nil {
			continue
		}
		if config.PerPathRuleSkips == nil {
			config.PerPathRuleSkips = map[string][][]string{}
		}
		config.PerPathRuleSkips[name] = groups
	}

	// ECS runs a fixer each time its config lists it
	var runs []fixer.Fixer
	var runPlaces, runIDs []int
	for key, at := range places {
		rule := config.Rules[ruleOf[key]]
		_, reports := rule.(fixer.ErrorReporter)
		if reports || !strings.HasSuffix(rule.Name(), "Fixer") {
			at = at[:1]
		}
		for _, place := range at {
			runs = append(runs, rule)
			runPlaces = append(runPlaces, place)
			runIDs = append(runIDs, ruleOf[key])
		}
	}
	// by priority as the standalone path; ECS dumps its fixers in the order it
	// runs them, so fixers of one priority keep their place in the config
	config.Rules = rules.ConfigOrder(runs, runPlaces, runIDs)

	sort.Strings(resolution.Unsupported)
	sort.Strings(resolution.ConfigIgnored)
	sort.Strings(resolution.PerPathSkips)

	return config, resolution, nil
}
