# ecs-rust

Rust port of ECS fixers, modeled 1:1 after [blink](../blink), the Go port.

Fixers work on a flat token stream shaped like PHP's `token_get_all`, the same model PHP-CS-Fixer uses, so rules port mechanically from blink and stay byte-exact with ECS.

## Layout

- `src/token.rs` - `Token` (`kind`, `part`, byte `value`, `pos`)
- `src/lexer.rs` - lossless PHP tokenizer, port of `blink/internal/lexer`
- `src/stream.rs` - mutable token stream, port of `blink/internal/tokens`
- `src/fixer.rs` - `Fixer` trait and priority-ordered `apply`
- `src/config.rs` - the rules to run
- `src/rules/` - ported fixers, registered in `rules::all()`

Token values are bytes, not `String`, so non-UTF-8 files round-trip unchanged.

## Usage

The command line is blink's, so ECS can run ecs-rust in place of blink:

```bash
cargo build --release
target/release/ecs-rust src tests
target/release/ecs-rust --fix src tests
target/release/ecs-rust --fix --config rules.json src tests
target/release/ecs-rust --fix --ecs-config ecs.json
target/release/ecs-rust --no-diffs --output-format json src
target/release/ecs-rust list-checkers
```

`--release` is quick to rebuild. The shipped binaries use `cargo build --profile dist`, which is slower to build and gives a faster binary, see [docs/ports.md](../docs/ports.md).

It prints ECS's report: a diff per file with the rules that changed it, the errors to fix by hand, and the exit code of ECS. `--output-format json` writes ECS's JSON report. `check` or `fix` as the first argument still works, as no option or `--fix`. `list-checkers --all` lists the rule names alone, one per line.

With `--fix`, each fixed file is linted with `$BLINK_PHP` (default: `php` on `PATH`) and left unchanged, with an error, when it no longer parses but the original does.

With a config, only the rules it lists run. It is blink's format, but any key other than `rules` is an error:

```json
{"rules": ["PhpCsFixer\\Fixer\\Strict\\StrictComparisonFixer"]}
```

Without one, all rules run except the risky ones, which can change what code does, and those that undo another rule, like `DisallowShortArraySyntaxSniff`.

`--ecs-config` reads what `vendor/bin/ecs dump-config` writes, as blink does: the paths, which paths on the command line replace, the rules with their options, and the skips, of paths and of rules everywhere or on some paths. Rules ecs-rust does not have, and options a rule does not take yet, are listed on stderr; such a rule runs with its default options. The indent can be four spaces, two spaces or a tab, as in blink.

Some sniffs fix nothing. They run only when a config lists them and report what they find in ECS's errors table; the run then exits with 1.

## Speed

ecs-rust against blink, from the `speed` job of the CI run on main at #473 (`bin/speed.sh vendor/*/`, the median of 5 runs each, check mode on copies already fixed):

| rules | blink | ecs-rust | faster |
|---|---|---|---|
| 496 that fix | 38.34 s | 3.53 s | 10.87x |
| 96 that only report | 19.16 s | 0.82 s | 23.31x |

The job now takes the median of 3 runs, with the `--release` build. It fails when ecs-rust is not faster than blink in both groups. Rules that undo a default one are left out, and so is `SyntaxSniff`, which runs `php -l`, so its time is PHP's. CI runners vary, so compare ratios rather than seconds; even the ratio moves by about 1x between runs (blink took 35 to 49 s for the same rules), so read the table below as a trend, not step by step.

The same job on the performance PRs:

| PR | change | fix | report |
|---|---|---|---|
| #463 | before the performance work | 8.43x | 24.02x |
| #464 | the lexer skips the operator scan for punctuation that starts no operator | 9.57x | 21.71x |
| #465 | the largest files go first | 8.86x | 24.45x |
| #466 | token text shares the source instead of copying it | 10.12x | 26.15x |
| #468 | the lexer lowercases keywords on the stack | 10.40x | 23.20x |
| #469 | blink's word index and candidate checks skip rules a file cannot concern | 11.31x | 24.59x |
| #470 | a write that changes nothing keeps the stream caches | 11.54x | 24.67x |
| #471 | Doctrine rules skip doc comments without annotations | 11.27x | 24.63x |
| #472 | four slow sniffs skip files without their trigger word | 10.64x | 23.48x |
| main at #473 | all of the above | 10.87x | 23.31x |

Locally, `bench/rust-before-after.sh` with #463 as base and main at #473, on this repo's `vendor/` (5235 files), 9 runs each, 24 threads of a Ryzen AI 9 HX 370, outputs identical:

| rules | wall | CPU |
|---|---|---|
| one cheap rule (`ElseifFixer`) | 0.08 -> 0.06 s (-26%) | 0.91 -> 0.34 s (-63%) |
| the 394 rules of ECS's prepared sets | 0.58 -> 0.51 s (-12%) | 10.95 -> 10.10 s (-8%) |
| all 648 rules of #463, risky and opposite ones included | 29.17 -> 27.56 s (-6%) | 667 -> 637 s (-5%) |

The less work the rules do, the more lexing and per-file overhead count, which is where most of the gains are.

To compare a change with main, `bench/rust-before-after.sh` builds both, runs them on the same corpus and fails if their outputs differ.

## Ported fixers

- `PHP_CodeSniffer\Standards\Generic\Sniffs\Arrays\ArrayIndentSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\Arrays\DisallowLongArraySyntaxSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\Arrays\DisallowShortArraySyntaxSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\Classes\DuplicateClassNameSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\Classes\OpeningBraceSameLineSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\CodeAnalysis\AssignmentInConditionSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\CodeAnalysis\EmptyPHPStatementSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\CodeAnalysis\EmptyStatementSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\CodeAnalysis\ForLoopShouldBeWhileLoopSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\CodeAnalysis\ForLoopWithTestFunctionCallSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\CodeAnalysis\JumbledIncrementerSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\CodeAnalysis\RequireExplicitBooleanOperatorPrecedenceSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\CodeAnalysis\UnconditionalIfStatementSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\CodeAnalysis\UnnecessaryFinalModifierSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\CodeAnalysis\UnusedFunctionParameterSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\CodeAnalysis\UselessOverridingMethodSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\Commenting\DocCommentSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\Commenting\FixmeSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\Commenting\TodoSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\ControlStructures\DisallowYodaConditionsSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\ControlStructures\InlineControlStructureSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\Files\ByteOrderMarkSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\Files\EndFileNewlineSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\Files\EndFileNoNewlineSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\Files\ExecutableFileSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\Files\InlineHTMLSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\Files\LineEndingsSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\Files\LineLengthSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\Files\LowercasedFilenameSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\Files\OneClassPerFileSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\Files\OneInterfacePerFileSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\Files\OneObjectStructurePerFileSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\Files\OneTraitPerFileSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\Formatting\DisallowMultipleStatementsSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\Formatting\MultipleStatementAlignmentSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\Formatting\SpaceAfterCastSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\Formatting\SpaceAfterNotSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\Formatting\SpaceBeforeCastSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\Functions\FunctionCallArgumentSpacingSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\Functions\OpeningFunctionBraceBsdAllmanSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\Functions\OpeningFunctionBraceKernighanRitchieSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\Metrics\CyclomaticComplexitySniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\Metrics\NestingLevelSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\NamingConventions\CamelCapsFunctionNameSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\NamingConventions\ConstructorNameSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\NamingConventions\InterfaceNameSuffixSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\NamingConventions\TraitNameSuffixSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\NamingConventions\UpperCaseConstantNameSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\PHP\BacktickOperatorSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\PHP\CharacterBeforePHPOpeningTagSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\PHP\ClosingPHPTagSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\PHP\DeprecatedFunctionsSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\PHP\DisallowAlternativePHPTagsSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\PHP\DisallowRequestSuperglobalSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\PHP\DisallowShortOpenTagSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\PHP\DiscourageGotoSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\PHP\ForbiddenFunctionsSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\PHP\LowerCaseConstantSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\PHP\LowerCaseKeywordSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\PHP\LowerCaseTypeSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\PHP\NoSilencedErrorsSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\PHP\RequireStrictTypesSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\PHP\SAPIUsageSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\PHP\SyntaxSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\PHP\UpperCaseConstantSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\Strings\UnnecessaryHeredocSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\Strings\UnnecessaryStringConcatSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\VersionControl\GitMergeConflictSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\VersionControl\SubversionPropertiesSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\WhiteSpace\ArbitraryParenthesesSpacingSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\WhiteSpace\DisallowSpaceIndentSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\WhiteSpace\DisallowTabIndentSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\WhiteSpace\GotoTargetSpacingSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\WhiteSpace\HereNowdocIdentifierSpacingSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\WhiteSpace\IncrementDecrementSpacingSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\WhiteSpace\LanguageConstructSpacingSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\WhiteSpace\ScopeIndentSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\WhiteSpace\SpreadOperatorSpacingAfterSniff`
- `PHP_CodeSniffer\Standards\PEAR\Sniffs\Classes\ClassDeclarationSniff`
- `PHP_CodeSniffer\Standards\PEAR\Sniffs\Commenting\ClassCommentSniff`
- `PHP_CodeSniffer\Standards\PEAR\Sniffs\Commenting\FileCommentSniff`
- `PHP_CodeSniffer\Standards\PEAR\Sniffs\Commenting\FunctionCommentSniff`
- `PHP_CodeSniffer\Standards\PEAR\Sniffs\Commenting\InlineCommentSniff`
- `PHP_CodeSniffer\Standards\PEAR\Sniffs\ControlStructures\ControlSignatureSniff`
- `PHP_CodeSniffer\Standards\PEAR\Sniffs\ControlStructures\MultiLineConditionSniff`
- `PHP_CodeSniffer\Standards\PEAR\Sniffs\Files\IncludingFileSniff`
- `PHP_CodeSniffer\Standards\PEAR\Sniffs\Formatting\MultiLineAssignmentSniff`
- `PHP_CodeSniffer\Standards\PEAR\Sniffs\Functions\FunctionCallSignatureSniff`
- `PHP_CodeSniffer\Standards\PEAR\Sniffs\Functions\FunctionDeclarationSniff`
- `PHP_CodeSniffer\Standards\PEAR\Sniffs\Functions\ValidDefaultValueSniff`
- `PHP_CodeSniffer\Standards\PEAR\Sniffs\NamingConventions\ValidClassNameSniff`
- `PHP_CodeSniffer\Standards\PEAR\Sniffs\NamingConventions\ValidFunctionNameSniff`
- `PHP_CodeSniffer\Standards\PEAR\Sniffs\NamingConventions\ValidVariableNameSniff`
- `PHP_CodeSniffer\Standards\PEAR\Sniffs\WhiteSpace\ObjectOperatorIndentSniff`
- `PHP_CodeSniffer\Standards\PEAR\Sniffs\WhiteSpace\ScopeClosingBraceSniff`
- `PHP_CodeSniffer\Standards\PEAR\Sniffs\WhiteSpace\ScopeIndentSniff`
- `PHP_CodeSniffer\Standards\PSR12\Sniffs\Classes\AnonClassDeclarationSniff`
- `PHP_CodeSniffer\Standards\PSR12\Sniffs\Classes\ClassInstantiationSniff`
- `PHP_CodeSniffer\Standards\PSR12\Sniffs\Classes\ClosingBraceSniff`
- `PHP_CodeSniffer\Standards\PSR12\Sniffs\Classes\OpeningBraceSpaceSniff`
- `PHP_CodeSniffer\Standards\PSR12\Sniffs\ControlStructures\BooleanOperatorPlacementSniff`
- `PHP_CodeSniffer\Standards\PSR12\Sniffs\ControlStructures\ControlStructureSpacingSniff`
- `PHP_CodeSniffer\Standards\PSR12\Sniffs\Files\DeclareStatementSniff`
- `PHP_CodeSniffer\Standards\PSR12\Sniffs\Files\FileHeaderSniff`
- `PHP_CodeSniffer\Standards\PSR12\Sniffs\Files\ImportStatementSniff`
- `PHP_CodeSniffer\Standards\PSR12\Sniffs\Files\OpenTagSniff`
- `PHP_CodeSniffer\Standards\PSR12\Sniffs\Functions\NullableTypeDeclarationSniff`
- `PHP_CodeSniffer\Standards\PSR12\Sniffs\Functions\ReturnTypeDeclarationSniff`
- `PHP_CodeSniffer\Standards\PSR12\Sniffs\Keywords\ShortFormTypeKeywordsSniff`
- `PHP_CodeSniffer\Standards\PSR12\Sniffs\Namespaces\CompoundNamespaceDepthSniff`
- `PHP_CodeSniffer\Standards\PSR12\Sniffs\Operators\OperatorSpacingSniff`
- `PHP_CodeSniffer\Standards\PSR12\Sniffs\Properties\ConstantVisibilitySniff`
- `PHP_CodeSniffer\Standards\PSR12\Sniffs\Traits\UseDeclarationSniff`
- `PHP_CodeSniffer\Standards\PSR1\Sniffs\Classes\ClassDeclarationSniff`
- `PHP_CodeSniffer\Standards\PSR1\Sniffs\Files\SideEffectsSniff`
- `PHP_CodeSniffer\Standards\PSR1\Sniffs\Methods\CamelCapsMethodNameSniff`
- `PHP_CodeSniffer\Standards\PSR2\Sniffs\Classes\ClassDeclarationSniff`
- `PHP_CodeSniffer\Standards\PSR2\Sniffs\Classes\PropertyDeclarationSniff`
- `PHP_CodeSniffer\Standards\PSR2\Sniffs\ControlStructures\ControlStructureSpacingSniff`
- `PHP_CodeSniffer\Standards\PSR2\Sniffs\ControlStructures\ElseIfDeclarationSniff`
- `PHP_CodeSniffer\Standards\PSR2\Sniffs\ControlStructures\SwitchDeclarationSniff`
- `PHP_CodeSniffer\Standards\PSR2\Sniffs\Files\ClosingTagSniff`
- `PHP_CodeSniffer\Standards\PSR2\Sniffs\Files\EndFileNewlineSniff`
- `PHP_CodeSniffer\Standards\PSR2\Sniffs\Methods\FunctionCallSignatureSniff`
- `PHP_CodeSniffer\Standards\PSR2\Sniffs\Methods\FunctionClosingBraceSniff`
- `PHP_CodeSniffer\Standards\PSR2\Sniffs\Methods\MethodDeclarationSniff`
- `PHP_CodeSniffer\Standards\PSR2\Sniffs\Namespaces\NamespaceDeclarationSniff`
- `PHP_CodeSniffer\Standards\PSR2\Sniffs\Namespaces\UseDeclarationSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\Arrays\ArrayBracketSpacingSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\Arrays\ArrayDeclarationSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\Classes\ClassDeclarationSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\Classes\ClassFileNameSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\Classes\LowercaseClassKeywordsSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\Classes\SelfMemberReferenceSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\Classes\ValidClassNameSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\Commenting\BlockCommentSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\Commenting\ClassCommentSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\Commenting\ClosingDeclarationCommentSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\Commenting\DocCommentAlignmentSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\Commenting\EmptyCatchCommentSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\Commenting\FileCommentSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\Commenting\FunctionCommentSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\Commenting\FunctionCommentThrowTagSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\Commenting\InlineCommentSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\Commenting\LongConditionClosingCommentSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\Commenting\PostStatementCommentSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\Commenting\VariableCommentSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\ControlStructures\ControlSignatureSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\ControlStructures\ElseIfDeclarationSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\ControlStructures\ForEachLoopDeclarationSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\ControlStructures\ForLoopDeclarationSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\ControlStructures\InlineIfDeclarationSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\ControlStructures\LowercaseDeclarationSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\ControlStructures\SwitchDeclarationSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\Files\FileExtensionSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\Formatting\OperatorBracketSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\Functions\FunctionDeclarationArgumentSpacingSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\Functions\FunctionDeclarationSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\Functions\FunctionDuplicateArgumentSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\Functions\GlobalFunctionSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\Functions\LowercaseFunctionKeywordsSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\Functions\MultiLineFunctionDeclarationSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\NamingConventions\ValidFunctionNameSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\NamingConventions\ValidVariableNameSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\Objects\ObjectInstantiationSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\Operators\ComparisonOperatorUsageSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\Operators\IncrementDecrementUsageSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\Operators\ValidLogicalOperatorsSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\PHP\CommentedOutCodeSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\PHP\DisallowBooleanStatementSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\PHP\DisallowComparisonAssignmentSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\PHP\DisallowInlineIfSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\PHP\DisallowMultipleAssignmentsSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\PHP\DisallowSizeFunctionsInLoopsSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\PHP\DiscouragedFunctionsSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\PHP\EmbeddedPhpSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\PHP\EvalSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\PHP\GlobalKeywordSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\PHP\HeredocSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\PHP\InnerFunctionsSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\PHP\LowercasePHPFunctionsSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\PHP\NonExecutableCodeSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\Scope\MemberVarScopeSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\Scope\MethodScopeSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\Scope\StaticThisUsageSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\Strings\ConcatenationSpacingSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\Strings\DoubleQuoteUsageSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\Strings\EchoedStringsSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\WhiteSpace\CastSpacingSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\WhiteSpace\ControlStructureSpacingSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\WhiteSpace\FunctionClosingBraceSpaceSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\WhiteSpace\FunctionOpeningBraceSpaceSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\WhiteSpace\FunctionSpacingSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\WhiteSpace\LogicalOperatorSpacingSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\WhiteSpace\MemberVarSpacingSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\WhiteSpace\ObjectOperatorSpacingSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\WhiteSpace\OperatorSpacingSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\WhiteSpace\ScopeClosingBraceSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\WhiteSpace\ScopeKeywordSpacingSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\WhiteSpace\SemicolonSpacingSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\WhiteSpace\SuperfluousWhitespaceSniff`
- `PHP_CodeSniffer\Standards\Zend\Sniffs\Files\ClosingTagSniff`
- `PHP_CodeSniffer\Standards\Zend\Sniffs\NamingConventions\ValidVariableNameSniff`
- `PhpCsFixer\Fixer\Alias\ArrayPushFixer`
- `PhpCsFixer\Fixer\Alias\BacktickToShellExecFixer`
- `PhpCsFixer\Fixer\Alias\EregToPregFixer`
- `PhpCsFixer\Fixer\Alias\MbStrFunctionsFixer`
- `PhpCsFixer\Fixer\Alias\ModernizeStrposFixer`
- `PhpCsFixer\Fixer\Alias\NoAliasFunctionsFixer`
- `PhpCsFixer\Fixer\Alias\NoAliasLanguageConstructCallFixer`
- `PhpCsFixer\Fixer\Alias\NoMixedEchoPrintFixer`
- `PhpCsFixer\Fixer\Alias\PowToExponentiationFixer`
- `PhpCsFixer\Fixer\Alias\RandomApiMigrationFixer`
- `PhpCsFixer\Fixer\Alias\SetTypeToCastFixer`
- `PhpCsFixer\Fixer\ArrayNotation\ArraySyntaxFixer`
- `PhpCsFixer\Fixer\ArrayNotation\NoMultilineWhitespaceAroundDoubleArrowFixer`
- `PhpCsFixer\Fixer\ArrayNotation\NoWhitespaceBeforeCommaInArrayFixer`
- `PhpCsFixer\Fixer\ArrayNotation\NoWhitespaceInEmptyArrayFixer`
- `PhpCsFixer\Fixer\ArrayNotation\NormalizeIndexBraceFixer`
- `PhpCsFixer\Fixer\ArrayNotation\ReturnToYieldFromFixer`
- `PhpCsFixer\Fixer\ArrayNotation\TrimArraySpacesFixer`
- `PhpCsFixer\Fixer\ArrayNotation\WhitespaceAfterCommaInArrayFixer`
- `PhpCsFixer\Fixer\ArrayNotation\YieldFromArrayToYieldsFixer`
- `PhpCsFixer\Fixer\AttributeNotation\AttributeBlockNoSpacesFixer`
- `PhpCsFixer\Fixer\AttributeNotation\AttributeEmptyParenthesesFixer`
- `PhpCsFixer\Fixer\AttributeNotation\OrderedAttributesFixer`
- `PhpCsFixer\Fixer\Basic\BracesPositionFixer`
- `PhpCsFixer\Fixer\Basic\EncodingFixer`
- `PhpCsFixer\Fixer\Basic\NoMultipleStatementsPerLineFixer`
- `PhpCsFixer\Fixer\Basic\NoTrailingCommaInSinglelineFixer`
- `PhpCsFixer\Fixer\Basic\NonPrintableCharacterFixer`
- `PhpCsFixer\Fixer\Basic\NumericLiteralSeparatorFixer`
- `PhpCsFixer\Fixer\Basic\OctalNotationFixer`
- `PhpCsFixer\Fixer\Basic\PsrAutoloadingFixer`
- `PhpCsFixer\Fixer\Basic\SingleLineEmptyBodyFixer`
- `PhpCsFixer\Fixer\Casing\ClassReferenceNameCasingFixer`
- `PhpCsFixer\Fixer\Casing\ConstantCaseFixer`
- `PhpCsFixer\Fixer\Casing\IntegerLiteralCaseFixer`
- `PhpCsFixer\Fixer\Casing\LowercaseKeywordsFixer`
- `PhpCsFixer\Fixer\Casing\LowercaseStaticReferenceFixer`
- `PhpCsFixer\Fixer\Casing\MagicConstantCasingFixer`
- `PhpCsFixer\Fixer\Casing\MagicMethodCasingFixer`
- `PhpCsFixer\Fixer\Casing\NativeFunctionCasingFixer`
- `PhpCsFixer\Fixer\Casing\NativeFunctionTypeDeclarationCasingFixer`
- `PhpCsFixer\Fixer\Casing\NativeTypeDeclarationCasingFixer`
- `PhpCsFixer\Fixer\CastNotation\CastSpacesFixer`
- `PhpCsFixer\Fixer\CastNotation\LowercaseCastFixer`
- `PhpCsFixer\Fixer\CastNotation\ModernizeTypesCastingFixer`
- `PhpCsFixer\Fixer\CastNotation\NoShortBoolCastFixer`
- `PhpCsFixer\Fixer\CastNotation\NoUnsetCastFixer`
- `PhpCsFixer\Fixer\CastNotation\ShortScalarCastFixer`
- `PhpCsFixer\Fixer\ClassNotation\ClassAttributesSeparationFixer`
- `PhpCsFixer\Fixer\ClassNotation\ClassDefinitionFixer`
- `PhpCsFixer\Fixer\ClassNotation\FinalClassFixer`
- `PhpCsFixer\Fixer\ClassNotation\FinalInternalClassFixer`
- `PhpCsFixer\Fixer\ClassNotation\FinalPublicMethodForAbstractClassFixer`
- `PhpCsFixer\Fixer\ClassNotation\ModernSerializationMethodsFixer`
- `PhpCsFixer\Fixer\ClassNotation\ModifierKeywordsFixer`
- `PhpCsFixer\Fixer\ClassNotation\NoBlankLinesAfterClassOpeningFixer`
- `PhpCsFixer\Fixer\ClassNotation\NoNullPropertyInitializationFixer`
- `PhpCsFixer\Fixer\ClassNotation\NoPhp4ConstructorFixer`
- `PhpCsFixer\Fixer\ClassNotation\NoRedundantReadonlyPropertyFixer`
- `PhpCsFixer\Fixer\ClassNotation\NoUnneededFinalMethodFixer`
- `PhpCsFixer\Fixer\ClassNotation\OrderedClassElementsFixer`
- `PhpCsFixer\Fixer\ClassNotation\OrderedInterfacesFixer`
- `PhpCsFixer\Fixer\ClassNotation\OrderedTraitsFixer`
- `PhpCsFixer\Fixer\ClassNotation\OrderedTypesFixer`
- `PhpCsFixer\Fixer\ClassNotation\PhpdocReadonlyClassCommentToKeywordFixer`
- `PhpCsFixer\Fixer\ClassNotation\ProtectedToPrivateFixer`
- `PhpCsFixer\Fixer\ClassNotation\SelfAccessorFixer`
- `PhpCsFixer\Fixer\ClassNotation\SelfStaticAccessorFixer`
- `PhpCsFixer\Fixer\ClassNotation\SingleClassElementPerStatementFixer`
- `PhpCsFixer\Fixer\ClassNotation\SingleTraitInsertPerStatementFixer`
- `PhpCsFixer\Fixer\ClassNotation\StaticPrivateMethodFixer`
- `PhpCsFixer\Fixer\ClassNotation\StringableForToStringFixer`
- `PhpCsFixer\Fixer\ClassNotation\VisibilityRequiredFixer`
- `PhpCsFixer\Fixer\ClassUsage\DateTimeImmutableFixer`
- `PhpCsFixer\Fixer\Comment\CommentToPhpdocFixer`
- `PhpCsFixer\Fixer\Comment\MultilineCommentOpeningClosingFixer`
- `PhpCsFixer\Fixer\Comment\NoEmptyCommentFixer`
- `PhpCsFixer\Fixer\Comment\NoTrailingWhitespaceInCommentFixer`
- `PhpCsFixer\Fixer\Comment\SingleLineCommentSpacingFixer`
- `PhpCsFixer\Fixer\Comment\SingleLineCommentStyleFixer`
- `PhpCsFixer\Fixer\ConstantNotation\NativeConstantInvocationFixer`
- `PhpCsFixer\Fixer\ControlStructure\ControlStructureBracesFixer`
- `PhpCsFixer\Fixer\ControlStructure\ControlStructureContinuationPositionFixer`
- `PhpCsFixer\Fixer\ControlStructure\ElseifFixer`
- `PhpCsFixer\Fixer\ControlStructure\EmptyLoopBodyFixer`
- `PhpCsFixer\Fixer\ControlStructure\EmptyLoopConditionFixer`
- `PhpCsFixer\Fixer\ControlStructure\IncludeFixer`
- `PhpCsFixer\Fixer\ControlStructure\NoAlternativeSyntaxFixer`
- `PhpCsFixer\Fixer\ControlStructure\NoBreakCommentFixer`
- `PhpCsFixer\Fixer\ControlStructure\NoSuperfluousElseifFixer`
- `PhpCsFixer\Fixer\ControlStructure\NoUnneededBracesFixer`
- `PhpCsFixer\Fixer\ControlStructure\NoUnneededControlParenthesesFixer`
- `PhpCsFixer\Fixer\ControlStructure\NoUselessElseFixer`
- `PhpCsFixer\Fixer\ControlStructure\SimplifiedIfReturnFixer`
- `PhpCsFixer\Fixer\ControlStructure\SwitchCaseSemicolonToColonFixer`
- `PhpCsFixer\Fixer\ControlStructure\SwitchCaseSpaceFixer`
- `PhpCsFixer\Fixer\ControlStructure\SwitchContinueToBreakFixer`
- `PhpCsFixer\Fixer\ControlStructure\TrailingCommaInMultilineFixer`
- `PhpCsFixer\Fixer\ControlStructure\YodaStyleFixer`
- `PhpCsFixer\Fixer\DoctrineAnnotation\DoctrineAnnotationArrayAssignmentFixer`
- `PhpCsFixer\Fixer\DoctrineAnnotation\DoctrineAnnotationBracesFixer`
- `PhpCsFixer\Fixer\DoctrineAnnotation\DoctrineAnnotationIndentationFixer`
- `PhpCsFixer\Fixer\DoctrineAnnotation\DoctrineAnnotationSpacesFixer`
- `PhpCsFixer\Fixer\FunctionNotation\CombineNestedDirnameFixer`
- `PhpCsFixer\Fixer\FunctionNotation\DateTimeCreateFromFormatCallFixer`
- `PhpCsFixer\Fixer\FunctionNotation\FopenFlagOrderFixer`
- `PhpCsFixer\Fixer\FunctionNotation\FopenFlagsFixer`
- `PhpCsFixer\Fixer\FunctionNotation\FunctionDeclarationFixer`
- `PhpCsFixer\Fixer\FunctionNotation\ImplodeCallFixer`
- `PhpCsFixer\Fixer\FunctionNotation\LambdaNotUsedImportFixer`
- `PhpCsFixer\Fixer\FunctionNotation\MethodArgumentSpaceFixer`
- `PhpCsFixer\Fixer\FunctionNotation\MultilinePromotedPropertiesFixer`
- `PhpCsFixer\Fixer\FunctionNotation\NativeFunctionInvocationFixer`
- `PhpCsFixer\Fixer\FunctionNotation\NoSpacesAfterFunctionNameFixer`
- `PhpCsFixer\Fixer\FunctionNotation\NoUnreachableDefaultArgumentValueFixer`
- `PhpCsFixer\Fixer\FunctionNotation\NoUselessPrintfFixer`
- `PhpCsFixer\Fixer\FunctionNotation\NoUselessSprintfFixer`
- `PhpCsFixer\Fixer\FunctionNotation\NullableTypeDeclarationForDefaultNullValueFixer`
- `PhpCsFixer\Fixer\FunctionNotation\PhpdocToParamTypeFixer`
- `PhpCsFixer\Fixer\FunctionNotation\PhpdocToPropertyTypeFixer`
- `PhpCsFixer\Fixer\FunctionNotation\PhpdocToReturnTypeFixer`
- `PhpCsFixer\Fixer\FunctionNotation\RegularCallableCallFixer`
- `PhpCsFixer\Fixer\FunctionNotation\ReturnTypeDeclarationFixer`
- `PhpCsFixer\Fixer\FunctionNotation\SingleLineThrowFixer`
- `PhpCsFixer\Fixer\FunctionNotation\StaticLambdaFixer`
- `PhpCsFixer\Fixer\FunctionNotation\UseArrowFunctionsFixer`
- `PhpCsFixer\Fixer\FunctionNotation\VoidReturnFixer`
- `PhpCsFixer\Fixer\Import\FullyQualifiedStrictTypesFixer`
- `PhpCsFixer\Fixer\Import\GlobalNamespaceImportFixer`
- `PhpCsFixer\Fixer\Import\GroupImportFixer`
- `PhpCsFixer\Fixer\Import\NoLeadingImportSlashFixer`
- `PhpCsFixer\Fixer\Import\NoUnneededImportAliasFixer`
- `PhpCsFixer\Fixer\Import\NoUnusedImportsFixer`
- `PhpCsFixer\Fixer\Import\OrderedImportsFixer`
- `PhpCsFixer\Fixer\Import\SingleImportPerStatementFixer`
- `PhpCsFixer\Fixer\Import\SingleLineAfterImportsFixer`
- `PhpCsFixer\Fixer\LanguageConstruct\ClassKeywordFixer`
- `PhpCsFixer\Fixer\LanguageConstruct\ClassKeywordRemoveFixer`
- `PhpCsFixer\Fixer\LanguageConstruct\CombineConsecutiveIssetsFixer`
- `PhpCsFixer\Fixer\LanguageConstruct\CombineConsecutiveUnsetsFixer`
- `PhpCsFixer\Fixer\LanguageConstruct\DeclareEqualNormalizeFixer`
- `PhpCsFixer\Fixer\LanguageConstruct\DeclareParenthesesFixer`
- `PhpCsFixer\Fixer\LanguageConstruct\DirConstantFixer`
- `PhpCsFixer\Fixer\LanguageConstruct\ErrorSuppressionFixer`
- `PhpCsFixer\Fixer\LanguageConstruct\ExplicitIndirectVariableFixer`
- `PhpCsFixer\Fixer\LanguageConstruct\FunctionToConstantFixer`
- `PhpCsFixer\Fixer\LanguageConstruct\GetClassToClassKeywordFixer`
- `PhpCsFixer\Fixer\LanguageConstruct\IsNullFixer`
- `PhpCsFixer\Fixer\LanguageConstruct\NoUnsetOnPropertyFixer`
- `PhpCsFixer\Fixer\LanguageConstruct\NullableTypeDeclarationFixer`
- `PhpCsFixer\Fixer\LanguageConstruct\SingleSpaceAroundConstructFixer`
- `PhpCsFixer\Fixer\ListNotation\ListSyntaxFixer`
- `PhpCsFixer\Fixer\NamespaceNotation\BlankLineAfterNamespaceFixer`
- `PhpCsFixer\Fixer\NamespaceNotation\BlankLinesBeforeNamespaceFixer`
- `PhpCsFixer\Fixer\NamespaceNotation\CleanNamespaceFixer`
- `PhpCsFixer\Fixer\NamespaceNotation\NoBlankLinesBeforeNamespaceFixer`
- `PhpCsFixer\Fixer\NamespaceNotation\NoLeadingNamespaceWhitespaceFixer`
- `PhpCsFixer\Fixer\NamespaceNotation\SingleBlankLineBeforeNamespaceFixer`
- `PhpCsFixer\Fixer\Naming\NoHomoglyphNamesFixer`
- `PhpCsFixer\Fixer\Operator\AssignNullCoalescingToCoalesceEqualFixer`
- `PhpCsFixer\Fixer\Operator\BinaryOperatorSpacesFixer`
- `PhpCsFixer\Fixer\Operator\ConcatSpaceFixer`
- `PhpCsFixer\Fixer\Operator\IncrementStyleFixer`
- `PhpCsFixer\Fixer\Operator\LogicalOperatorsFixer`
- `PhpCsFixer\Fixer\Operator\LongToShorthandOperatorFixer`
- `PhpCsFixer\Fixer\Operator\NewExpressionParenthesesFixer`
- `PhpCsFixer\Fixer\Operator\NewWithParenthesesFixer`
- `PhpCsFixer\Fixer\Operator\NoSpaceAroundDoubleColonFixer`
- `PhpCsFixer\Fixer\Operator\NoUselessConcatOperatorFixer`
- `PhpCsFixer\Fixer\Operator\NoUselessNullsafeOperatorFixer`
- `PhpCsFixer\Fixer\Operator\NotOperatorWithSpaceFixer`
- `PhpCsFixer\Fixer\Operator\NotOperatorWithSuccessorSpaceFixer`
- `PhpCsFixer\Fixer\Operator\ObjectOperatorWithoutWhitespaceFixer`
- `PhpCsFixer\Fixer\Operator\OperatorLinebreakFixer`
- `PhpCsFixer\Fixer\Operator\StandardizeIncrementFixer`
- `PhpCsFixer\Fixer\Operator\StandardizeNotEqualsFixer`
- `PhpCsFixer\Fixer\Operator\TernaryOperatorSpacesFixer`
- `PhpCsFixer\Fixer\Operator\TernaryToElvisOperatorFixer`
- `PhpCsFixer\Fixer\Operator\TernaryToNullCoalescingFixer`
- `PhpCsFixer\Fixer\Operator\UnaryOperatorSpacesFixer`
- `PhpCsFixer\Fixer\PhpTag\BlankLineAfterOpeningTagFixer`
- `PhpCsFixer\Fixer\PhpTag\EchoTagSyntaxFixer`
- `PhpCsFixer\Fixer\PhpTag\FullOpeningTagFixer`
- `PhpCsFixer\Fixer\PhpTag\LinebreakAfterOpeningTagFixer`
- `PhpCsFixer\Fixer\PhpTag\NoClosingTagFixer`
- `PhpCsFixer\Fixer\PhpUnit\PhpUnitAssertNewNamesFixer`
- `PhpCsFixer\Fixer\PhpUnit\PhpUnitAttributesFixer`
- `PhpCsFixer\Fixer\PhpUnit\PhpUnitConstructFixer`
- `PhpCsFixer\Fixer\PhpUnit\PhpUnitDataProviderMethodOrderFixer`
- `PhpCsFixer\Fixer\PhpUnit\PhpUnitDataProviderNameFixer`
- `PhpCsFixer\Fixer\PhpUnit\PhpUnitDataProviderReturnTypeFixer`
- `PhpCsFixer\Fixer\PhpUnit\PhpUnitDataProviderStaticFixer`
- `PhpCsFixer\Fixer\PhpUnit\PhpUnitDedicateAssertFixer`
- `PhpCsFixer\Fixer\PhpUnit\PhpUnitDedicateAssertInternalTypeFixer`
- `PhpCsFixer\Fixer\PhpUnit\PhpUnitExpectationFixer`
- `PhpCsFixer\Fixer\PhpUnit\PhpUnitFqcnAnnotationFixer`
- `PhpCsFixer\Fixer\PhpUnit\PhpUnitInternalClassFixer`
- `PhpCsFixer\Fixer\PhpUnit\PhpUnitMethodCasingFixer`
- `PhpCsFixer\Fixer\PhpUnit\PhpUnitMockFixer`
- `PhpCsFixer\Fixer\PhpUnit\PhpUnitMockShortWillReturnFixer`
- `PhpCsFixer\Fixer\PhpUnit\PhpUnitNamespacedFixer`
- `PhpCsFixer\Fixer\PhpUnit\PhpUnitNoExpectationAnnotationFixer`
- `PhpCsFixer\Fixer\PhpUnit\PhpUnitSetUpTearDownVisibilityFixer`
- `PhpCsFixer\Fixer\PhpUnit\PhpUnitSizeClassFixer`
- `PhpCsFixer\Fixer\PhpUnit\PhpUnitStrictFixer`
- `PhpCsFixer\Fixer\PhpUnit\PhpUnitTestAnnotationFixer`
- `PhpCsFixer\Fixer\PhpUnit\PhpUnitTestCaseStaticMethodCallsFixer`
- `PhpCsFixer\Fixer\PhpUnit\PhpUnitTestClassRequiresCoversFixer`
- `PhpCsFixer\Fixer\Phpdoc\AlignMultilineCommentFixer`
- `PhpCsFixer\Fixer\Phpdoc\GeneralPhpdocAnnotationRemoveFixer`
- `PhpCsFixer\Fixer\Phpdoc\NoBlankLinesAfterPhpdocFixer`
- `PhpCsFixer\Fixer\Phpdoc\NoEmptyPhpdocFixer`
- `PhpCsFixer\Fixer\Phpdoc\NoSuperfluousPhpdocTagsFixer`
- `PhpCsFixer\Fixer\Phpdoc\PhpdocAddMissingParamAnnotationFixer`
- `PhpCsFixer\Fixer\Phpdoc\PhpdocAlignFixer`
- `PhpCsFixer\Fixer\Phpdoc\PhpdocAnnotationWithoutDotFixer`
- `PhpCsFixer\Fixer\Phpdoc\PhpdocArrayTypeFixer`
- `PhpCsFixer\Fixer\Phpdoc\PhpdocIndentFixer`
- `PhpCsFixer\Fixer\Phpdoc\PhpdocInlineTagNormalizerFixer`
- `PhpCsFixer\Fixer\Phpdoc\PhpdocLineSpanFixer`
- `PhpCsFixer\Fixer\Phpdoc\PhpdocListTypeFixer`
- `PhpCsFixer\Fixer\Phpdoc\PhpdocNoAccessFixer`
- `PhpCsFixer\Fixer\Phpdoc\PhpdocNoAliasTagFixer`
- `PhpCsFixer\Fixer\Phpdoc\PhpdocNoDuplicateTypesFixer`
- `PhpCsFixer\Fixer\Phpdoc\PhpdocNoEmptyReturnFixer`
- `PhpCsFixer\Fixer\Phpdoc\PhpdocNoPackageFixer`
- `PhpCsFixer\Fixer\Phpdoc\PhpdocNoUselessInheritdocFixer`
- `PhpCsFixer\Fixer\Phpdoc\PhpdocOrderByValueFixer`
- `PhpCsFixer\Fixer\Phpdoc\PhpdocOrderFixer`
- `PhpCsFixer\Fixer\Phpdoc\PhpdocParamOrderFixer`
- `PhpCsFixer\Fixer\Phpdoc\PhpdocReturnSelfReferenceFixer`
- `PhpCsFixer\Fixer\Phpdoc\PhpdocScalarFixer`
- `PhpCsFixer\Fixer\Phpdoc\PhpdocSeparationFixer`
- `PhpCsFixer\Fixer\Phpdoc\PhpdocSingleLineVarSpacingFixer`
- `PhpCsFixer\Fixer\Phpdoc\PhpdocSummaryFixer`
- `PhpCsFixer\Fixer\Phpdoc\PhpdocTagCasingFixer`
- `PhpCsFixer\Fixer\Phpdoc\PhpdocTagNoNamedArgumentsFixer`
- `PhpCsFixer\Fixer\Phpdoc\PhpdocTagTypeFixer`
- `PhpCsFixer\Fixer\Phpdoc\PhpdocToCommentFixer`
- `PhpCsFixer\Fixer\Phpdoc\PhpdocTrimConsecutiveBlankLineSeparationFixer`
- `PhpCsFixer\Fixer\Phpdoc\PhpdocTrimFixer`
- `PhpCsFixer\Fixer\Phpdoc\PhpdocTypesFixer`
- `PhpCsFixer\Fixer\Phpdoc\PhpdocTypesNoDuplicatesFixer`
- `PhpCsFixer\Fixer\Phpdoc\PhpdocTypesOrderFixer`
- `PhpCsFixer\Fixer\Phpdoc\PhpdocVarAnnotationCorrectOrderFixer`
- `PhpCsFixer\Fixer\Phpdoc\PhpdocVarWithoutNameFixer`
- `PhpCsFixer\Fixer\ReturnNotation\NoUselessReturnFixer`
- `PhpCsFixer\Fixer\ReturnNotation\ReturnAssignmentFixer`
- `PhpCsFixer\Fixer\ReturnNotation\SimplifiedNullReturnFixer`
- `PhpCsFixer\Fixer\Semicolon\MultilineWhitespaceBeforeSemicolonsFixer`
- `PhpCsFixer\Fixer\Semicolon\NoEmptyStatementFixer`
- `PhpCsFixer\Fixer\Semicolon\NoSinglelineWhitespaceBeforeSemicolonsFixer`
- `PhpCsFixer\Fixer\Semicolon\SemicolonAfterInstructionFixer`
- `PhpCsFixer\Fixer\Semicolon\SpaceAfterSemicolonFixer`
- `PhpCsFixer\Fixer\Strict\DeclareStrictTypesFixer`
- `PhpCsFixer\Fixer\Strict\StrictComparisonFixer`
- `PhpCsFixer\Fixer\Strict\StrictParamFixer`
- `PhpCsFixer\Fixer\StringNotation\ExplicitStringVariableFixer`
- `PhpCsFixer\Fixer\StringNotation\HeredocClosingMarkerFixer`
- `PhpCsFixer\Fixer\StringNotation\HeredocToNowdocFixer`
- `PhpCsFixer\Fixer\StringNotation\MultilineStringToHeredocFixer`
- `PhpCsFixer\Fixer\StringNotation\NoBinaryStringFixer`
- `PhpCsFixer\Fixer\StringNotation\NoTrailingWhitespaceInStringFixer`
- `PhpCsFixer\Fixer\StringNotation\SimpleToComplexStringVariableFixer`
- `PhpCsFixer\Fixer\StringNotation\SingleQuoteFixer`
- `PhpCsFixer\Fixer\StringNotation\StringImplicitBackslashesFixer`
- `PhpCsFixer\Fixer\StringNotation\StringLengthToEmptyFixer`
- `PhpCsFixer\Fixer\StringNotation\StringLineEndingFixer`
- `PhpCsFixer\Fixer\Whitespace\ArrayIndentationFixer`
- `PhpCsFixer\Fixer\Whitespace\BlankLineBeforeStatementFixer`
- `PhpCsFixer\Fixer\Whitespace\BlankLineBetweenImportGroupsFixer`
- `PhpCsFixer\Fixer\Whitespace\CompactNullableTypeDeclarationFixer`
- `PhpCsFixer\Fixer\Whitespace\HeredocIndentationFixer`
- `PhpCsFixer\Fixer\Whitespace\IndentationTypeFixer`
- `PhpCsFixer\Fixer\Whitespace\LineEndingFixer`
- `PhpCsFixer\Fixer\Whitespace\MethodChainingIndentationFixer`
- `PhpCsFixer\Fixer\Whitespace\NoExtraBlankLinesFixer`
- `PhpCsFixer\Fixer\Whitespace\NoSpacesAroundOffsetFixer`
- `PhpCsFixer\Fixer\Whitespace\NoTrailingWhitespaceFixer`
- `PhpCsFixer\Fixer\Whitespace\NoWhitespaceInBlankLineFixer`
- `PhpCsFixer\Fixer\Whitespace\SingleBlankLineAtEofFixer`
- `PhpCsFixer\Fixer\Whitespace\SpacesInsideParenthesesFixer`
- `PhpCsFixer\Fixer\Whitespace\StatementIndentationFixer`
- `PhpCsFixer\Fixer\Whitespace\TypeDeclarationSpacesFixer`
- `PhpCsFixer\Fixer\Whitespace\TypesSpacesFixer`
- `SlevomatCodingStandard\Sniffs\Arrays\AlphabeticallySortedByKeysSniff`
- `SlevomatCodingStandard\Sniffs\Arrays\ArrayAccessSniff`
- `SlevomatCodingStandard\Sniffs\Arrays\MultiLineArrayEndBracketPlacementSniff`
- `SlevomatCodingStandard\Sniffs\Arrays\SingleLineArrayWhitespaceSniff`
- `SlevomatCodingStandard\Sniffs\Arrays\TrailingArrayCommaSniff`
- `SlevomatCodingStandard\Sniffs\Attributes\AttributeAndTargetSpacingSniff`
- `SlevomatCodingStandard\Sniffs\Attributes\DisallowAttributesJoiningSniff`
- `SlevomatCodingStandard\Sniffs\Attributes\DisallowMultipleAttributesPerLineSniff`
- `SlevomatCodingStandard\Sniffs\Attributes\RequireAttributeAfterDocCommentSniff`
- `SlevomatCodingStandard\Sniffs\Classes\BackedEnumTypeSpacingSniff`
- `SlevomatCodingStandard\Sniffs\Classes\ClassConstantVisibilitySniff`
- `SlevomatCodingStandard\Sniffs\Classes\ClassKeywordOrderSniff`
- `SlevomatCodingStandard\Sniffs\Classes\ClassMemberSpacingSniff`
- `SlevomatCodingStandard\Sniffs\Classes\ClassStructureSniff`
- `SlevomatCodingStandard\Sniffs\Classes\ConstantSpacingSniff`
- `SlevomatCodingStandard\Sniffs\Classes\DisallowLateStaticBindingForConstantsSniff`
- `SlevomatCodingStandard\Sniffs\Classes\DisallowMultiConstantDefinitionSniff`
- `SlevomatCodingStandard\Sniffs\Classes\DisallowMultiPropertyDefinitionSniff`
- `SlevomatCodingStandard\Sniffs\Classes\DisallowStringExpressionPropertyFetchSniff`
- `SlevomatCodingStandard\Sniffs\Classes\EmptyLinesAroundClassBracesSniff`
- `SlevomatCodingStandard\Sniffs\Classes\EnumCaseSpacingSniff`
- `SlevomatCodingStandard\Sniffs\Classes\MethodSpacingSniff`
- `SlevomatCodingStandard\Sniffs\Classes\ModernClassNameReferenceSniff`
- `SlevomatCodingStandard\Sniffs\Classes\ParentCallSpacingSniff`
- `SlevomatCodingStandard\Sniffs\Classes\PropertyDeclarationSniff`
- `SlevomatCodingStandard\Sniffs\Classes\PropertySpacingSniff`
- `SlevomatCodingStandard\Sniffs\Classes\ReadonlyClassSniff`
- `SlevomatCodingStandard\Sniffs\Classes\RequireAbstractOrFinalSniff`
- `SlevomatCodingStandard\Sniffs\Classes\RequireConstructorPropertyPromotionSniff`
- `SlevomatCodingStandard\Sniffs\Classes\RequireMultiLineMethodSignatureSniff`
- `SlevomatCodingStandard\Sniffs\Classes\RequireSelfReferenceSniff`
- `SlevomatCodingStandard\Sniffs\Classes\RequireSingleLineMethodSignatureSniff`
- `SlevomatCodingStandard\Sniffs\Classes\TraitUseDeclarationSniff`
- `SlevomatCodingStandard\Sniffs\Classes\TraitUseOrderSniff`
- `SlevomatCodingStandard\Sniffs\Classes\TraitUseSpacingSniff`
- `SlevomatCodingStandard\Sniffs\Classes\UselessLateStaticBindingSniff`
- `SlevomatCodingStandard\Sniffs\Commenting\AnnotationNameSniff`
- `SlevomatCodingStandard\Sniffs\Commenting\DisallowCommentAfterCodeSniff`
- `SlevomatCodingStandard\Sniffs\Commenting\DisallowOneLinePropertyDocCommentSniff`
- `SlevomatCodingStandard\Sniffs\Commenting\DocCommentSpacingSniff`
- `SlevomatCodingStandard\Sniffs\Commenting\EmptyCommentSniff`
- `SlevomatCodingStandard\Sniffs\Commenting\InlineDocCommentDeclarationSniff`
- `SlevomatCodingStandard\Sniffs\Commenting\RequireOneLineDocCommentSniff`
- `SlevomatCodingStandard\Sniffs\Commenting\RequireOneLinePropertyDocCommentSniff`
- `SlevomatCodingStandard\Sniffs\Commenting\ThrowsAnnotationsOrderSniff`
- `SlevomatCodingStandard\Sniffs\Commenting\UselessFunctionDocCommentSniff`
- `SlevomatCodingStandard\Sniffs\Commenting\UselessInheritDocCommentSniff`
- `SlevomatCodingStandard\Sniffs\ControlStructures\AssignmentInConditionSniff`
- `SlevomatCodingStandard\Sniffs\ControlStructures\BlockControlStructureSpacingSniff`
- `SlevomatCodingStandard\Sniffs\ControlStructures\DisallowContinueWithoutIntegerOperandInSwitchSniff`
- `SlevomatCodingStandard\Sniffs\ControlStructures\DisallowShortTernaryOperatorSniff`
- `SlevomatCodingStandard\Sniffs\ControlStructures\DisallowTrailingMultiLineTernaryOperatorSniff`
- `SlevomatCodingStandard\Sniffs\ControlStructures\DisallowYodaComparisonSniff`
- `SlevomatCodingStandard\Sniffs\ControlStructures\EarlyExitSniff`
- `SlevomatCodingStandard\Sniffs\ControlStructures\JumpStatementsSpacingSniff`
- `SlevomatCodingStandard\Sniffs\ControlStructures\LanguageConstructWithParenthesesSniff`
- `SlevomatCodingStandard\Sniffs\ControlStructures\NewWithParenthesesSniff`
- `SlevomatCodingStandard\Sniffs\ControlStructures\NewWithoutParenthesesSniff`
- `SlevomatCodingStandard\Sniffs\ControlStructures\RequireMultiLineConditionSniff`
- `SlevomatCodingStandard\Sniffs\ControlStructures\RequireMultiLineTernaryOperatorSniff`
- `SlevomatCodingStandard\Sniffs\ControlStructures\RequireNullCoalesceEqualOperatorSniff`
- `SlevomatCodingStandard\Sniffs\ControlStructures\RequireNullCoalesceOperatorSniff`
- `SlevomatCodingStandard\Sniffs\ControlStructures\RequireNullSafeObjectOperatorSniff`
- `SlevomatCodingStandard\Sniffs\ControlStructures\RequireShortTernaryOperatorSniff`
- `SlevomatCodingStandard\Sniffs\ControlStructures\RequireSingleLineConditionSniff`
- `SlevomatCodingStandard\Sniffs\ControlStructures\RequireTernaryOperatorSniff`
- `SlevomatCodingStandard\Sniffs\ControlStructures\RequireYodaComparisonSniff`
- `SlevomatCodingStandard\Sniffs\ControlStructures\UselessIfConditionWithReturnSniff`
- `SlevomatCodingStandard\Sniffs\ControlStructures\UselessTernaryOperatorSniff`
- `SlevomatCodingStandard\Sniffs\Exceptions\CatchExceptionsOrderSniff`
- `SlevomatCodingStandard\Sniffs\Exceptions\DeadCatchSniff`
- `SlevomatCodingStandard\Sniffs\Exceptions\ReferenceThrowableOnlySniff`
- `SlevomatCodingStandard\Sniffs\Exceptions\RequireNonCapturingCatchSniff`
- `SlevomatCodingStandard\Sniffs\Functions\ArrowFunctionDeclarationSniff`
- `SlevomatCodingStandard\Sniffs\Functions\DisallowTrailingCommaInCallSniff`
- `SlevomatCodingStandard\Sniffs\Functions\DisallowTrailingCommaInClosureUseSniff`
- `SlevomatCodingStandard\Sniffs\Functions\DisallowTrailingCommaInDeclarationSniff`
- `SlevomatCodingStandard\Sniffs\Functions\NamedArgumentSpacingSniff`
- `SlevomatCodingStandard\Sniffs\Functions\RequireArrowFunctionSniff`
- `SlevomatCodingStandard\Sniffs\Functions\RequireMultiLineCallSniff`
- `SlevomatCodingStandard\Sniffs\Functions\RequireSingleLineCallSniff`
- `SlevomatCodingStandard\Sniffs\Functions\RequireTrailingCommaInCallSniff`
- `SlevomatCodingStandard\Sniffs\Functions\RequireTrailingCommaInClosureUseSniff`
- `SlevomatCodingStandard\Sniffs\Functions\RequireTrailingCommaInDeclarationSniff`
- `SlevomatCodingStandard\Sniffs\Functions\StaticClosureSniff`
- `SlevomatCodingStandard\Sniffs\Functions\StrictCallSniff`
- `SlevomatCodingStandard\Sniffs\Functions\UnusedInheritedVariablePassedToClosureSniff`
- `SlevomatCodingStandard\Sniffs\Functions\UselessParameterDefaultValueSniff`
- `SlevomatCodingStandard\Sniffs\Namespaces\AlphabeticallySortedUsesSniff`
- `SlevomatCodingStandard\Sniffs\Namespaces\FullyQualifiedClassNameInAnnotationSniff`
- `SlevomatCodingStandard\Sniffs\Namespaces\FullyQualifiedExceptionsSniff`
- `SlevomatCodingStandard\Sniffs\Namespaces\FullyQualifiedGlobalConstantsSniff`
- `SlevomatCodingStandard\Sniffs\Namespaces\FullyQualifiedGlobalFunctionsSniff`
- `SlevomatCodingStandard\Sniffs\Namespaces\NamespaceDeclarationSniff`
- `SlevomatCodingStandard\Sniffs\Namespaces\NamespaceSpacingSniff`
- `SlevomatCodingStandard\Sniffs\Namespaces\ReferenceUsedNamesOnlySniff`
- `SlevomatCodingStandard\Sniffs\Namespaces\UnusedUsesSniff`
- `SlevomatCodingStandard\Sniffs\Namespaces\UseDoesNotStartWithBackslashSniff`
- `SlevomatCodingStandard\Sniffs\Namespaces\UseFromSameNamespaceSniff`
- `SlevomatCodingStandard\Sniffs\Namespaces\UseSpacingSniff`
- `SlevomatCodingStandard\Sniffs\Namespaces\UselessAliasSniff`
- `SlevomatCodingStandard\Sniffs\Numbers\DisallowNumericLiteralSeparatorSniff`
- `SlevomatCodingStandard\Sniffs\Numbers\RequireNumericLiteralSeparatorSniff`
- `SlevomatCodingStandard\Sniffs\Operators\DisallowEqualOperatorsSniff`
- `SlevomatCodingStandard\Sniffs\Operators\NegationOperatorSpacingSniff`
- `SlevomatCodingStandard\Sniffs\Operators\RequireCombinedAssignmentOperatorSniff`
- `SlevomatCodingStandard\Sniffs\Operators\SpreadOperatorSpacingSniff`
- `SlevomatCodingStandard\Sniffs\PHP\DisallowDirectMagicInvokeCallSniff`
- `SlevomatCodingStandard\Sniffs\PHP\ReferenceSpacingSniff`
- `SlevomatCodingStandard\Sniffs\PHP\RequireExplicitAssertionSniff`
- `SlevomatCodingStandard\Sniffs\PHP\RequireNowdocSniff`
- `SlevomatCodingStandard\Sniffs\PHP\ShortListSniff`
- `SlevomatCodingStandard\Sniffs\PHP\TypeCastSniff`
- `SlevomatCodingStandard\Sniffs\PHP\UselessParenthesesSniff`
- `SlevomatCodingStandard\Sniffs\PHP\UselessSemicolonSniff`
- `SlevomatCodingStandard\Sniffs\TypeHints\ClassConstantTypeHintSniff`
- `SlevomatCodingStandard\Sniffs\TypeHints\DeclareStrictTypesSniff`
- `SlevomatCodingStandard\Sniffs\TypeHints\DisallowArrayTypeHintSyntaxSniff`
- `SlevomatCodingStandard\Sniffs\TypeHints\LongTypeHintsSniff`
- `SlevomatCodingStandard\Sniffs\TypeHints\NullTypeHintOnLastPositionSniff`
- `SlevomatCodingStandard\Sniffs\TypeHints\NullableTypeForNullDefaultValueSniff`
- `SlevomatCodingStandard\Sniffs\TypeHints\ParameterTypeHintSniff`
- `SlevomatCodingStandard\Sniffs\TypeHints\ParameterTypeHintSpacingSniff`
- `SlevomatCodingStandard\Sniffs\TypeHints\PropertyTypeHintSniff`
- `SlevomatCodingStandard\Sniffs\TypeHints\RequireTrailingCommaInArrayShapeSniff`
- `SlevomatCodingStandard\Sniffs\TypeHints\ReturnTypeHintSniff`
- `SlevomatCodingStandard\Sniffs\TypeHints\ReturnTypeHintSpacingSniff`
- `SlevomatCodingStandard\Sniffs\TypeHints\UselessConstantTypeHintSniff`
- `SlevomatCodingStandard\Sniffs\Variables\UselessVariableSniff`
- `SlevomatCodingStandard\Sniffs\Whitespaces\DuplicateSpacesSniff`
- `Symplify\CodingStandard\Fixer\Annotation\RemoveEventSubscriberDescriptionFixer`
- `Symplify\CodingStandard\Fixer\Annotation\RemoveMethodNameDuplicateDescriptionFixer`
- `Symplify\CodingStandard\Fixer\Annotation\RemovePHPStormAnnotationFixer`
- `Symplify\CodingStandard\Fixer\Annotation\RemovePropertyVariableNameDescriptionFixer`
- `Symplify\CodingStandard\Fixer\ArrayNotation\ArrayListItemNewlineFixer`
- `Symplify\CodingStandard\Fixer\ArrayNotation\ArrayOpenerAndCloserNewlineFixer`
- `Symplify\CodingStandard\Fixer\ArrayNotation\StandaloneLineInMultilineArrayFixer`
- `Symplify\CodingStandard\Fixer\Commenting\AddMissingParamNameFixer`
- `Symplify\CodingStandard\Fixer\Commenting\AddMissingVarNameFixer`
- `Symplify\CodingStandard\Fixer\Commenting\DoubleAsteriskInlineVarFixer`
- `Symplify\CodingStandard\Fixer\Commenting\FixParamNameTypoFixer`
- `Symplify\CodingStandard\Fixer\Commenting\FixTagTypoFixer`
- `Symplify\CodingStandard\Fixer\Commenting\MergeDocBlockStartFixer`
- `Symplify\CodingStandard\Fixer\Commenting\RemoveDeadParamFixer`
- `Symplify\CodingStandard\Fixer\Commenting\RemoveDeadVarThisFixer`
- `Symplify\CodingStandard\Fixer\Commenting\RemoveParamDescriptionDuplicateNameFixer`
- `Symplify\CodingStandard\Fixer\Commenting\RemoveParamNameReferenceFixer`
- `Symplify\CodingStandard\Fixer\Commenting\RemoveSuperfluousReturnNameFixer`
- `Symplify\CodingStandard\Fixer\Commenting\RemoveSuperfluousVarNameFixer`
- `Symplify\CodingStandard\Fixer\Commenting\RemoveUselessDefaultCommentFixer`
- `Symplify\CodingStandard\Fixer\Commenting\SingleLineInlineVarDocBlockFixer`
- `Symplify\CodingStandard\Fixer\Commenting\SwitchedTypeAndNameFixer`
- `Symplify\CodingStandard\Fixer\Commenting\TypeToVarTagFixer`
- `Symplify\CodingStandard\Fixer\ConstantNotation\RemoveSlashFromNativeConstantFixer`
- `Symplify\CodingStandard\Fixer\LineLength\LineLengthFixer`
- `Symplify\CodingStandard\Fixer\Spacing\MethodChainingNewlineFixer`
- `Symplify\CodingStandard\Fixer\Spacing\NoBlankLineBetweenImportsFixer`
- `Symplify\CodingStandard\Fixer\Spacing\SpaceAfterCommaHereNowDocFixer`
- `Symplify\CodingStandard\Fixer\Spacing\StandaloneLineConstructorParamFixer`
- `Symplify\CodingStandard\Fixer\Spacing\StandaloneLinePlainConstructorParamFixer`
- `Symplify\CodingStandard\Fixer\Spacing\StandaloneLinePromotedPropertyFixer`
- `Symplify\CodingStandard\Fixer\Spacing\StandaloneLineRequiredParamFixer`
- `Symplify\CodingStandard\Fixer\Spacing\StandaloneLineSymfonyAttributeParamFixer`
- `Symplify\CodingStandard\Fixer\Strict\BlankLineAfterStrictTypesFixer`

## Adding a fixer

1. Port the blink rule from `blink/internal/fixer/rules/` to `src/rules/<name>.rs`, implementing `Fixer` with the priority from blink's `priorities.go`.
2. Register it in `src/rules/mod.rs`. If it can change what code does, let `is_risky` return true. If it undoes what a default rule does, let `is_opposite` return true. If it only reports, implement `ReportOnly` from `src/phpcs_report.rs` instead.
3. Run `bin/blink-cases.sh` (needs `go` and `jq`): it adds every source in blink's tests for the rule, with blink's result, to `tests/blink_cases.rs`.
4. Extend the mutation in `bin/parity.sh` so the rule has work to do.

## Checks

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
bin/parity.sh [--mutate] <dir>...   # blink vs ecs-rust, byte-exact
```
