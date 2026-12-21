//! Runs rules on the fixtures of Slevomat in blink's test data, where the
//! ".fixed.php" files hold what ECS makes of them.

use std::path::Path;

use ecs_rust::fixer::Fixer;
use ecs_rust::rules::*;
use ecs_rust::stream::Stream;

const CASES: &[(&dyn Fixer, &str)] = &[
    (
        &RequireMultiLineCall,
        "Functions/requireMultiLineCallNoErrors",
    ),
    (
        &RequireMultiLineCall,
        "Functions/requireMultiLineCallUnicodeLineLength",
    ),
    (
        &RequireMultiLineCall,
        "Functions/requireMultiLineCallErrors",
    ),
    (
        &RequireSingleLineCall,
        "Functions/requireSingleLineCallNoErrors",
    ),
    (
        &RequireSingleLineCall,
        "Functions/requireSingleLineCallErrors",
    ),
    (
        &RequireSingleLineCall,
        "Functions/requireSingleLineCallEnclosingStructuresErrors",
    ),
    (&AlphabeticallySortedUses, "Namespaces/incorrectOrder"),
    (
        &AlphabeticallySortedUses,
        "Namespaces/incorrectOrderIntertwinedWithClasses",
    ),
    (&AlphabeticallySortedUses, "Namespaces/correctOrder"),
    (
        &AlphabeticallySortedUses,
        "Namespaces/correctOrderSimilarNamespaces",
    ),
    (
        &AlphabeticallySortedUses,
        "Namespaces/incorrectOrderSimilarNamespaces",
    ),
    (&AlphabeticallySortedUses, "Namespaces/alphabeticalPatrik"),
    (
        &AlphabeticallySortedUses,
        "Namespaces/alphabeticalMultiPartUseNotFixable",
    ),
    (
        &AlphabeticallySortedUses,
        "Namespaces/alphabeticalGroupUseNotFixable",
    ),
    (
        &AlphabeticallySortedUses,
        "Namespaces/fixableAlphabeticalSortedUses",
    ),
    (
        &AlphabeticallySortedUses,
        "Namespaces/fixableAlphabeticalSortedUsesWithCommentBeforeFirst",
    ),
    (
        &AlphabeticallySortedUses,
        "Namespaces/fixableAlphabeticalSortedUsesWithDocComment",
    ),
    (
        &RequireSingleLineCondition,
        "ControlStructures/requireSingleLineConditionNoErrors",
    ),
    (
        &RequireSingleLineCondition,
        "ControlStructures/requireSingleLineConditionErrors",
    ),
    (
        &RequireSingleLineCondition,
        "ControlStructures/requireSingleLineConditionLiveCoding",
    ),
    (&EarlyExit, "ControlStructures/earlyExitAlternativeSyntax"),
    (
        &EarlyExit,
        "ControlStructures/earlyExitElseWithoutCurlyBraces",
    ),
    (&EarlyExit, "ControlStructures/earlyExitElseifWithSpace"),
    (
        &EarlyExit,
        "ControlStructures/earlyExitElseifWithoutCurlyBraces",
    ),
    (&EarlyExit, "ControlStructures/earlyExitErrors"),
    (
        &EarlyExit,
        "ControlStructures/earlyExitIfWithoutCurlyBraces",
    ),
    (&EarlyExit, "ControlStructures/earlyExitInvalidElseif"),
    (&EarlyExit, "ControlStructures/earlyExitNoErrors"),
    (
        &EarlyExit,
        "ControlStructures/earlyExitIgnoredStandaloneIfInScope",
    ),
    (
        &DeclareStrictTypesSniff,
        "TypeHints/declareStrictTypesTwoNewlinesAfterError",
    ),
    (
        &DeclareStrictTypesSniff,
        "TypeHints/fixableDeclareStrictTypesIncorrectFormatOneSpace",
    ),
    (
        &DeclareStrictTypesSniff,
        "TypeHints/fixableDeclareStrictTypesMissingWithTicks",
    ),
    (
        &DeclareStrictTypesSniff,
        "TypeHints/fixableDeclareStrictTypesDisabled",
    ),
    (
        &RequireSingleLineMethodSignature,
        "Classes/requireSingleLineMethodSignatureNoErrors",
    ),
    (
        &RequireSingleLineMethodSignature,
        "Classes/requireSingleLineMethodSignatureErrors",
    ),
];

fn fix(f: &dyn Fixer, src: &[u8]) -> String {
    let mut s = Stream::from_source(src);
    let _ = f.is_candidate(&s) && f.fix(&mut s);
    s.clear_empty_tokens();
    String::from_utf8(s.render()).unwrap()
}

#[test]
fn fixes_like_ecs() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../blink/internal/fixer/rules/testdata/slevomat");
    for (f, file) in CASES {
        let src = std::fs::read(dir.join(format!("{file}.php"))).unwrap();
        // there is none when nothing changes
        let want = std::fs::read(dir.join(format!("{file}.fixed.php")));
        let want = String::from_utf8(want.unwrap_or_else(|_| src.clone())).unwrap();
        assert_eq!(fix(*f, &src), want, "{file}");
    }
}
