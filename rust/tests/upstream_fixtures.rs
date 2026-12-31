//! Runs every sniff on the test files of its own project. The expected files hold
//! what ECS makes of them, see bin/phpcs-fixtures.sh and bin/slevomat-golden.php.

use std::fs;
use std::path::{Path, PathBuf};

use ecs_rust::fixer::Fixer;
use ecs_rust::json::Value;
use ecs_rust::runner::{find_errors, fix_source};
use ecs_rust::{ecs_config, rules};

/// PHP_CodeSniffer runs a sniff again until the file is stable, or this often.
const MAX_LOOPS: usize = 50;

/// These run the loop to a conflict on their own, where ECS stops.
const ONE_PASS: [&str; 3] = [
    r"PHP_CodeSniffer\Standards\PSR2\Sniffs\Classes\ClassDeclarationSniff",
    r"PHP_CodeSniffer\Standards\Squiz\Sniffs\PHP\EmbeddedPhpSniff",
    r"PHP_CodeSniffer\Standards\Generic\Sniffs\WhiteSpace\ScopeIndentSniff",
];

/// These read the file on disk, and the year of the clock.
const NOT_FROM_SOURCE: [&str; 3] = [
    r"PHP_CodeSniffer\Standards\Generic\Sniffs\Files\ExecutableFileSniff",
    r"PHP_CodeSniffer\Standards\Generic\Sniffs\PHP\SyntaxSniff",
    r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Commenting\FileCommentSniff",
];

/// Test files where ecs-rust still differs from ECS. Fix the rule and remove its
/// line, never add one.
const KNOWN: [&str; 33] = [
    "phpcs/Generic/Classes/OpeningBraceSameLineUnitTest.inc",
    "phpcs/Generic/ControlStructures/InlineControlStructureUnitTest.13.inc",
    "phpcs/Generic/Functions/OpeningFunctionBraceBsdAllmanUnitTest.inc",
    "phpcs/Generic/PHP/LowerCaseTypeUnitTest.1.inc",
    "phpcs/Generic/PHP/LowerCaseTypeUnitTest.2.inc",
    "phpcs/Generic/PHP/RequireStrictTypesUnitTest.10.inc",
    "phpcs/Generic/PHP/RequireStrictTypesUnitTest.2.inc",
    "phpcs/Generic/PHP/RequireStrictTypesUnitTest.5.inc",
    "phpcs/Generic/PHP/RequireStrictTypesUnitTest.6.inc",
    "phpcs/PSR12/Functions/NullableTypeDeclarationUnitTest.inc",
    "phpcs/PSR2/ControlStructures/SwitchDeclarationUnitTest.inc",
    "phpcs/PSR2/Namespaces/UseDeclarationUnitTest.16.inc",
    "phpcs/PSR2/Namespaces/UseDeclarationUnitTest.5.inc",
    "phpcs/Squiz/Classes/SelfMemberReferenceUnitTest.inc",
    "phpcs/Squiz/PHP/EmbeddedPhpUnitTest.1.inc",
    "phpcs/Squiz/PHP/EmbeddedPhpUnitTest.3.inc",
    "phpcs/Squiz/WhiteSpace/CastSpacingUnitTest.inc",
    "phpcs/Squiz/WhiteSpace/ScopeKeywordSpacingUnitTest.3.inc",
    "phpcs_operator/PSR12.OperatorSpacing.php",
    "phpcs_operator/Squiz.InlineIfDeclaration.php",
    "phpcs_operator/Squiz.OperatorBracket.php",
    "phpcs_operator/Squiz.OperatorSpacing.php",
    "slevomat/Arrays/alphabeticallySortedByKeysNoErrors",
    "slevomat/Attributes/disallowedAttributesJoiningInvalidAttribute",
    "slevomat/Commenting/annotationNameErrors",
    "slevomat/Commenting/disallowCommentAfterCodeNoErrors",
    "slevomat/Commenting/emptyCommentErrors",
    "slevomat/ControlStructures/newWithoutParenthesesErrors",
    "slevomat/ControlStructures/requireNullSafeObjectOperatorErrors",
    "slevomat/ControlStructures/requireShortTernaryOperatorErrors",
    "slevomat/Exceptions/exceptionReferences",
    "slevomat/Namespaces/namespaceDeclarationDisallowedContentBetweenNamespaceNameAndSemicolonErrors",
    "slevomat/TypeHints/nullTypeHintOnLastPositionErrors",
];

/// Sniffs that fix, but do not report yet what has to be fixed by hand. Port the
/// errors and remove the line, never add one.
const SILENT: [&str; 42] = [
    r"PHP_CodeSniffer\Standards\Generic\Sniffs\Arrays\DisallowLongArraySyntaxSniff",
    r"PHP_CodeSniffer\Standards\Generic\Sniffs\Commenting\DocCommentSniff",
    r"PHP_CodeSniffer\Standards\Generic\Sniffs\Formatting\DisallowMultipleStatementsSniff",
    r"PHP_CodeSniffer\Standards\Generic\Sniffs\Formatting\SpaceAfterCastSniff",
    r"PHP_CodeSniffer\Standards\Generic\Sniffs\Formatting\SpaceAfterNotSniff",
    r"PHP_CodeSniffer\Standards\Generic\Sniffs\Functions\OpeningFunctionBraceBsdAllmanSniff",
    r"PHP_CodeSniffer\Standards\Generic\Sniffs\WhiteSpace\DisallowSpaceIndentSniff",
    r"PHP_CodeSniffer\Standards\Generic\Sniffs\WhiteSpace\DisallowTabIndentSniff",
    r"PHP_CodeSniffer\Standards\Generic\Sniffs\WhiteSpace\GotoTargetSpacingSniff",
    r"PHP_CodeSniffer\Standards\Generic\Sniffs\WhiteSpace\IncrementDecrementSpacingSniff",
    r"PHP_CodeSniffer\Standards\Generic\Sniffs\WhiteSpace\LanguageConstructSpacingSniff",
    r"PHP_CodeSniffer\Standards\Generic\Sniffs\WhiteSpace\SpreadOperatorSpacingAfterSniff",
    r"PHP_CodeSniffer\Standards\PEAR\Sniffs\Classes\ClassDeclarationSniff",
    r"PHP_CodeSniffer\Standards\PEAR\Sniffs\ControlStructures\MultiLineConditionSniff",
    r"PHP_CodeSniffer\Standards\PEAR\Sniffs\Functions\FunctionDeclarationSniff",
    r"PHP_CodeSniffer\Standards\PSR12\Sniffs\Files\DeclareStatementSniff",
    r"PHP_CodeSniffer\Standards\PSR12\Sniffs\Files\FileHeaderSniff",
    r"PHP_CodeSniffer\Standards\PSR12\Sniffs\Functions\NullableTypeDeclarationSniff",
    r"PHP_CodeSniffer\Standards\PSR12\Sniffs\Functions\ReturnTypeDeclarationSniff",
    r"PHP_CodeSniffer\Standards\PSR12\Sniffs\Traits\UseDeclarationSniff",
    r"PHP_CodeSniffer\Standards\PSR2\Sniffs\Classes\ClassDeclarationSniff",
    r"PHP_CodeSniffer\Standards\PSR2\Sniffs\Classes\PropertyDeclarationSniff",
    r"PHP_CodeSniffer\Standards\PSR2\Sniffs\ControlStructures\SwitchDeclarationSniff",
    r"PHP_CodeSniffer\Standards\PSR2\Sniffs\Methods\MethodDeclarationSniff",
    r"PHP_CodeSniffer\Standards\PSR2\Sniffs\Namespaces\UseDeclarationSniff",
    r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Arrays\ArrayDeclarationSniff",
    r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Classes\ClassDeclarationSniff",
    r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Commenting\BlockCommentSniff",
    r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Commenting\InlineCommentSniff",
    r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Commenting\LongConditionClosingCommentSniff",
    r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Commenting\PostStatementCommentSniff",
    r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Commenting\VariableCommentSniff",
    r"PHP_CodeSniffer\Standards\Squiz\Sniffs\ControlStructures\ControlSignatureSniff",
    r"PHP_CodeSniffer\Standards\Squiz\Sniffs\ControlStructures\ForLoopDeclarationSniff",
    r"PHP_CodeSniffer\Standards\Squiz\Sniffs\ControlStructures\InlineIfDeclarationSniff",
    r"PHP_CodeSniffer\Standards\Squiz\Sniffs\ControlStructures\SwitchDeclarationSniff",
    r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Formatting\OperatorBracketSniff",
    r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Functions\FunctionDeclarationArgumentSpacingSniff",
    r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Functions\MultiLineFunctionDeclarationSniff",
    r"PHP_CodeSniffer\Standards\Squiz\Sniffs\PHP\EmbeddedPhpSniff",
    r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Strings\DoubleQuoteUsageSniff",
    r"PHP_CodeSniffer\Standards\Squiz\Sniffs\WhiteSpace\OperatorSpacingSniff",
];

fn fixtures(dir: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(dir)
}

fn fix(rule: &[Box<dyn Fixer>], src: &[u8]) -> Vec<u8> {
    let loops = if ONE_PASS.contains(&rule[0].name()) {
        1
    } else {
        MAX_LOOPS
    };
    let mut code = src.to_vec();
    for _ in 0..loops {
        let (next, applied) = fix_source(rule, &code);
        if applied.is_empty() {
            break;
        }
        code = next;
    }
    code
}

fn errors(rule: &[Box<dyn Fixer>], src: &[u8], path: &Path) -> Vec<String> {
    find_errors(rule, src, path)
        .iter()
        .map(|e| {
            let message = e.message.replace('\\', r"\\");
            let message = message.replace('\n', r"\n").replace('\t', r"\t");
            format!("{}\t{}\t{message}", e.line, e.checker)
        })
        .collect()
}

fn sorted_lines(path: &Path) -> Vec<String> {
    let text = fs::read_to_string(path).unwrap_or_default();
    let mut lines: Vec<_> = text.lines().map(String::from).collect();
    lines.sort();
    lines
}

/// Fails on a file that differs, unless it is known, and on a known one that matches.
fn assert_only_known(dir: &str, wrong: &[(String, String)]) {
    let new: Vec<_> = wrong
        .iter()
        .filter(|(file, _)| !KNOWN.contains(&file.as_str()))
        .map(|(file, diff)| format!("{file}: {diff}"))
        .collect();
    assert!(new.is_empty(), "{} differ\n{}", new.len(), new.join("\n"));

    let fixed: Vec<_> = KNOWN
        .iter()
        .filter(|known| known.starts_with(dir) && !wrong.iter().any(|(file, _)| file == *known))
        .collect();
    assert!(fixed.is_empty(), "remove from KNOWN: {fixed:?}");
}

/// The first line that differs, enough to find the mismatch.
fn first_diff(got: &[u8], want: &[u8]) -> String {
    let (got, want) = (String::from_utf8_lossy(got), String::from_utf8_lossy(want));
    let line = got
        .split('\n')
        .zip(want.split('\n'))
        .position(|(got, want)| got != want);
    match line {
        Some(i) => format!(
            "line {}\n   got: {:?}\n  want: {:?}",
            i + 1,
            got.split('\n').nth(i).unwrap(),
            want.split('\n').nth(i).unwrap()
        ),
        None => "the length differs".to_string(),
    }
}

/// The test files of "PHP_CodeSniffer\Standards\Squiz\Sniffs\PHP\EvalSniff" are
/// Squiz/PHP/EvalUnitTest.inc, or EvalUnitTest.1.inc and up.
fn phpcs_inputs(rule: &dyn Fixer) -> Option<Vec<PathBuf>> {
    let name = rule.name().strip_prefix(r"PHP_CodeSniffer\Standards\")?;
    let parts: Vec<_> = name.strip_suffix("Sniff")?.split('\\').collect();
    let dir = fixtures("phpcs").join(parts[0]).join(parts[2]);
    let prefix = format!("{}UnitTest.", parts[3]);
    let mut inputs: Vec<_> = fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
        .map(|entry| entry.unwrap().path())
        .filter(|path| {
            let file = path.file_name().unwrap().to_str().unwrap();
            file.starts_with(&prefix) && file.ends_with(".inc")
        })
        .collect();
    inputs.sort();
    assert!(!inputs.is_empty(), "no test files of {}", rule.name());
    Some(inputs)
}

#[test]
fn php_codesniffer() {
    let mut wrong = Vec::new();
    let mut checked = 0;
    for rule in rules::all() {
        let rule = [rule];
        let Some(inputs) = phpcs_inputs(rule[0].as_ref()) else {
            continue;
        };
        if NOT_FROM_SOURCE.contains(&rule[0].name()) {
            continue;
        }
        for input in inputs {
            checked += 1;
            let id = input.strip_prefix(fixtures("")).unwrap();
            let id = id.to_str().unwrap().replace('\\', "/");
            let src = fs::read(&input).unwrap();
            let want = fs::read(input.with_extension("inc.fixed")).unwrap_or_else(|_| src.clone());
            let got = fix(&rule, &src);
            if got != want {
                wrong.push((id.clone(), first_diff(&got, &want)));
            }

            let want = sorted_lines(&input.with_extension("inc.errors"));
            if !rule[0].reports() {
                if !want.is_empty() && !SILENT.contains(&rule[0].name()) {
                    wrong.push((id, format!("not reported: {want:?}")));
                }
                continue;
            }
            // ECS got each file as <name>.inc.php
            let name = format!("{}.php", input.file_name().unwrap().to_str().unwrap());
            let mut got = errors(&rule, &got, Path::new(&name));
            got.sort();
            if got != want {
                wrong.push((id, format!("\n   got: {got:?}\n  want: {want:?}")));
            }
        }
    }
    let reporting: Vec<_> = rules::all()
        .iter()
        .filter(|rule| rule.reports() && SILENT.contains(&rule.name()))
        .map(|rule| rule.name())
        .collect();
    assert!(reporting.is_empty(), "remove from SILENT: {reporting:?}");
    assert!(checked > 400, "only {checked} files");
    assert_only_known("phpcs/", &wrong);
}

/// DNF types, and by-reference closures that PHP_CodeSniffer misreads in a ternary.
#[test]
fn php_codesniffer_operators() {
    let dir = fixtures("phpcs_operator");
    let src = fs::read(dir.join("input.php")).unwrap();
    let mut wrong = Vec::new();
    let mut checked = 0;
    for rule in rules::all() {
        let Some(name) = rule.name().strip_prefix(r"PHP_CodeSniffer\Standards\") else {
            continue;
        };
        let parts: Vec<_> = name.strip_suffix("Sniff").unwrap().split('\\').collect();
        let file = format!("{}.{}.php", parts[0], parts[3]);
        let Ok(want) = fs::read(dir.join(&file)) else {
            continue;
        };
        checked += 1;
        let got = fix(&[rule], &src);
        if got != want {
            let id = format!("phpcs_operator/{file}");
            wrong.push((id, first_diff(&got, &want)));
        }
    }
    assert_eq!(checked, 4);
    assert_only_known("phpcs_operator/", &wrong);
}

#[test]
fn slevomat() {
    let dir = fixtures("slevomat");
    let cases = Value::parse(&fs::read_to_string(dir.join("cases.json")).unwrap()).unwrap();
    let mut wrong = Vec::new();
    for case in cases.as_array().unwrap() {
        let text = |key| case.get(key).and_then(Value::as_str);
        let sniff = text("sniff").unwrap();
        let file = text("file").unwrap();
        let mut base = file.strip_suffix(".php").unwrap().to_string();
        if let Some(variant) = text("variant") {
            base = format!("{base}.{variant}");
        }

        let rule = rules::all().into_iter().find(|rule| rule.name() == sniff);
        let mut rule = rule.unwrap_or_else(|| panic!("no rule {sniff}"));
        if let Some(config) = case.get("config") {
            rule = rule.with_config(config).unwrap_or(rule);
        }
        let rule = [rule];

        let id = format!("slevomat/{base}");
        let src = fs::read(dir.join(file)).unwrap();
        let want = fs::read(dir.join(format!("{base}.fixed.php"))).unwrap_or_else(|_| src.clone());
        let (got, _) = fix_source(&rule, &src);
        if got != want {
            wrong.push((id.clone(), first_diff(&got, &want)));
        }
        if case.get("unstable").is_none() {
            let (again, _) = fix_source(&rule, &want);
            if again != want {
                wrong.push((id.clone(), format!("again, {}", first_diff(&again, &want))));
            }
        }

        if rule[0].is_report_only() {
            let mut got = errors(&rule, &src, Path::new("a.php"));
            got.sort();
            let want = sorted_lines(&dir.join(format!("{base}.errors")));
            if got != want {
                wrong.push((id, format!("\n   got: {got:?}\n  want: {want:?}")));
            }
        }
    }
    assert_only_known("slevomat/", &wrong);
}

/// PHP-CS-Fixer bugs that ecs-rust copies on purpose. tests/Blink/UpstreamBugFixtureTest.php
/// holds the PHP side to the same files.
#[test]
fn upstream_bugs() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests/Blink/Fixture/UpstreamBug");
    let mut checked = 0;
    for case in fs::read_dir(dir).unwrap() {
        let case = case.unwrap().path();
        let config = fs::read_to_string(case.join("checkers.json")).unwrap();
        let config = ecs_config::read(&config).unwrap();
        let src = fs::read(case.join("input.php")).unwrap();
        let want = fs::read(case.join("expected.php")).unwrap();
        let (got, _) = fix_source(&config.fixers, &src);
        assert!(
            got == want,
            "{}: {}",
            case.display(),
            first_diff(&got, &want)
        );
        checked += 1;
    }
    assert!(checked > 0);
}
