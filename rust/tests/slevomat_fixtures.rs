//! Runs rules on the fixtures of Slevomat in blink's test data, where the
//! ".fixed.php" files hold what ECS makes of them.

use std::path::Path;

use ecs_rust::fixer::Fixer;
use ecs_rust::rules::*;
use ecs_rust::stream::Stream;

fn cases() -> Vec<(Box<dyn Fixer>, &'static str)> {
    vec![
        (
            Box::new(RequireMultiLineCall::default()),
            "Functions/requireMultiLineCallNoErrors",
        ),
        (
            Box::new(RequireMultiLineCall::default()),
            "Functions/requireMultiLineCallUnicodeLineLength",
        ),
        (
            Box::new(RequireMultiLineCall::default()),
            "Functions/requireMultiLineCallErrors",
        ),
        (
            Box::new(RequireSingleLineCall::default()),
            "Functions/requireSingleLineCallNoErrors",
        ),
        (
            Box::new(RequireSingleLineCall::default()),
            "Functions/requireSingleLineCallErrors",
        ),
        (
            Box::new(RequireSingleLineCall::default()),
            "Functions/requireSingleLineCallEnclosingStructuresErrors",
        ),
        (
            Box::new(AlphabeticallySortedUses::default()),
            "Namespaces/incorrectOrder",
        ),
        (
            Box::new(AlphabeticallySortedUses::default()),
            "Namespaces/incorrectOrderIntertwinedWithClasses",
        ),
        (
            Box::new(AlphabeticallySortedUses::default()),
            "Namespaces/correctOrder",
        ),
        (
            Box::new(AlphabeticallySortedUses::default()),
            "Namespaces/correctOrderSimilarNamespaces",
        ),
        (
            Box::new(AlphabeticallySortedUses::default()),
            "Namespaces/incorrectOrderSimilarNamespaces",
        ),
        (
            Box::new(AlphabeticallySortedUses::default()),
            "Namespaces/alphabeticalPatrik",
        ),
        (
            Box::new(AlphabeticallySortedUses::default()),
            "Namespaces/alphabeticalMultiPartUseNotFixable",
        ),
        (
            Box::new(AlphabeticallySortedUses::default()),
            "Namespaces/alphabeticalGroupUseNotFixable",
        ),
        (
            Box::new(AlphabeticallySortedUses::default()),
            "Namespaces/fixableAlphabeticalSortedUses",
        ),
        (
            Box::new(AlphabeticallySortedUses::default()),
            "Namespaces/fixableAlphabeticalSortedUsesWithCommentBeforeFirst",
        ),
        (
            Box::new(AlphabeticallySortedUses::default()),
            "Namespaces/fixableAlphabeticalSortedUsesWithDocComment",
        ),
        (
            Box::new(RequireSingleLineCondition),
            "ControlStructures/requireSingleLineConditionNoErrors",
        ),
        (
            Box::new(RequireSingleLineCondition),
            "ControlStructures/requireSingleLineConditionErrors",
        ),
        (
            Box::new(RequireSingleLineCondition),
            "ControlStructures/requireSingleLineConditionLiveCoding",
        ),
        (
            Box::new(EarlyExit),
            "ControlStructures/earlyExitAlternativeSyntax",
        ),
        (
            Box::new(EarlyExit),
            "ControlStructures/earlyExitElseWithoutCurlyBraces",
        ),
        (
            Box::new(EarlyExit),
            "ControlStructures/earlyExitElseifWithSpace",
        ),
        (
            Box::new(EarlyExit),
            "ControlStructures/earlyExitElseifWithoutCurlyBraces",
        ),
        (Box::new(EarlyExit), "ControlStructures/earlyExitErrors"),
        (
            Box::new(EarlyExit),
            "ControlStructures/earlyExitIfWithoutCurlyBraces",
        ),
        (
            Box::new(EarlyExit),
            "ControlStructures/earlyExitInvalidElseif",
        ),
        (Box::new(EarlyExit), "ControlStructures/earlyExitNoErrors"),
        (
            Box::new(EarlyExit),
            "ControlStructures/earlyExitIgnoredStandaloneIfInScope",
        ),
        (
            Box::new(DeclareStrictTypesSniff::default()),
            "TypeHints/declareStrictTypesTwoNewlinesAfterError",
        ),
        (
            Box::new(DeclareStrictTypesSniff::default()),
            "TypeHints/fixableDeclareStrictTypesIncorrectFormatOneSpace",
        ),
        (
            Box::new(DeclareStrictTypesSniff::default()),
            "TypeHints/fixableDeclareStrictTypesMissingWithTicks",
        ),
        (
            Box::new(DeclareStrictTypesSniff::default()),
            "TypeHints/fixableDeclareStrictTypesDisabled",
        ),
        (
            Box::new(RequireSingleLineMethodSignature),
            "Classes/requireSingleLineMethodSignatureNoErrors",
        ),
        (
            Box::new(RequireSingleLineMethodSignature),
            "Classes/requireSingleLineMethodSignatureErrors",
        ),
    ]
}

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
    for (f, file) in cases() {
        let src = std::fs::read(dir.join(format!("{file}.php"))).unwrap();
        // there is none when nothing changes
        let want = std::fs::read(dir.join(format!("{file}.fixed.php")));
        let want = String::from_utf8(want.unwrap_or_else(|_| src.clone())).unwrap();
        assert_eq!(fix(f.as_ref(), &src), want, "{file}");
    }
}
