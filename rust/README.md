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

```bash
cargo build --release
target/release/ecs-rust check src tests
target/release/ecs-rust fix src tests
target/release/ecs-rust fix --config rules.json src tests
target/release/ecs-rust list-checkers
```

With a config, only the rules it lists run. It is blink's format, but any key other than `rules` is an error:

```json
{"rules": ["PhpCsFixer\\Fixer\\Strict\\StrictComparisonFixer"]}
```

Without one, all rules run except the risky ones, which can change what code does.

## Ported fixers

- `PHP_CodeSniffer\Standards\Generic\Sniffs\Arrays\DisallowLongArraySyntaxSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\ControlStructures\InlineControlStructureSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\Files\EndFileNewlineSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\Formatting\DisallowMultipleStatementsSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\Formatting\SpaceAfterCastSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\Formatting\SpaceAfterNotSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\Formatting\SpaceBeforeCastSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\Functions\FunctionCallArgumentSpacingSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\PHP\LowerCaseConstantSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\PHP\LowerCaseKeywordSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\WhiteSpace\DisallowTabIndentSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\WhiteSpace\HereNowdocIdentifierSpacingSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\WhiteSpace\LanguageConstructSpacingSniff`
- `PHP_CodeSniffer\Standards\Generic\Sniffs\WhiteSpace\SpreadOperatorSpacingAfterSniff`
- `PHP_CodeSniffer\Standards\PEAR\Sniffs\Commenting\InlineCommentSniff`
- `PHP_CodeSniffer\Standards\PSR12\Sniffs\Classes\ClassInstantiationSniff`
- `PHP_CodeSniffer\Standards\PSR12\Sniffs\Classes\OpeningBraceSpaceSniff`
- `PHP_CodeSniffer\Standards\PSR12\Sniffs\Files\DeclareStatementSniff`
- `PHP_CodeSniffer\Standards\PSR12\Sniffs\Files\OpenTagSniff`
- `PHP_CodeSniffer\Standards\PSR12\Sniffs\Functions\ReturnTypeDeclarationSniff`
- `PHP_CodeSniffer\Standards\PSR12\Sniffs\Traits\UseDeclarationSniff`
- `PHP_CodeSniffer\Standards\PSR2\Sniffs\Classes\PropertyDeclarationSniff`
- `PHP_CodeSniffer\Standards\PSR2\Sniffs\ControlStructures\SwitchDeclarationSniff`
- `PHP_CodeSniffer\Standards\PSR2\Sniffs\Files\ClosingTagSniff`
- `PHP_CodeSniffer\Standards\PSR2\Sniffs\Files\EndFileNewlineSniff`
- `PHP_CodeSniffer\Standards\PSR2\Sniffs\Methods\FunctionClosingBraceSniff`
- `PHP_CodeSniffer\Standards\PSR2\Sniffs\Methods\MethodDeclarationSniff`
- `PHP_CodeSniffer\Standards\PSR2\Sniffs\Namespaces\NamespaceDeclarationSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\Arrays\ArrayBracketSpacingSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\Classes\LowercaseClassKeywordsSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\Classes\SelfMemberReferenceSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\Commenting\DocCommentAlignmentSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\ControlStructures\ControlSignatureSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\ControlStructures\ForLoopDeclarationSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\Functions\LowercaseFunctionKeywordsSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\Strings\DoubleQuoteUsageSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\WhiteSpace\FunctionOpeningBraceSpaceSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\WhiteSpace\LogicalOperatorSpacingSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\WhiteSpace\SemicolonSpacingSniff`
- `PHP_CodeSniffer\Standards\Squiz\Sniffs\WhiteSpace\SuperfluousWhitespaceSniff`
- `PHP_CodeSniffer\Standards\Zend\Sniffs\Files\ClosingTagSniff`
- `PhpCsFixer\Fixer\Alias\ArrayPushFixer`
- `PhpCsFixer\Fixer\Alias\BacktickToShellExecFixer`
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
- `PhpCsFixer\Fixer\Basic\SingleLineEmptyBodyFixer`
- `PhpCsFixer\Fixer\Casing\ClassReferenceNameCasingFixer`
- `PhpCsFixer\Fixer\Casing\ConstantCaseFixer`
- `PhpCsFixer\Fixer\Casing\IntegerLiteralCaseFixer`
- `PhpCsFixer\Fixer\Casing\LowercaseKeywordsFixer`
- `PhpCsFixer\Fixer\Casing\LowercaseStaticReferenceFixer`
- `PhpCsFixer\Fixer\Casing\MagicConstantCasingFixer`
- `PhpCsFixer\Fixer\Casing\MagicMethodCasingFixer`
- `PhpCsFixer\Fixer\Casing\NativeFunctionCasingFixer`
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
- `SlevomatCodingStandard\Sniffs\Arrays\SingleLineArrayWhitespaceSniff`
- `SlevomatCodingStandard\Sniffs\Arrays\TrailingArrayCommaSniff`
- `SlevomatCodingStandard\Sniffs\Attributes\DisallowAttributesJoiningSniff`
- `SlevomatCodingStandard\Sniffs\Classes\ClassMemberSpacingSniff`
- `SlevomatCodingStandard\Sniffs\Classes\ConstantSpacingSniff`
- `SlevomatCodingStandard\Sniffs\Classes\DisallowMultiConstantDefinitionSniff`
- `SlevomatCodingStandard\Sniffs\Classes\DisallowMultiPropertyDefinitionSniff`
- `SlevomatCodingStandard\Sniffs\Classes\DisallowStringExpressionPropertyFetchSniff`
- `SlevomatCodingStandard\Sniffs\Classes\MethodSpacingSniff`
- `SlevomatCodingStandard\Sniffs\Classes\ModernClassNameReferenceSniff`
- `SlevomatCodingStandard\Sniffs\Classes\ParentCallSpacingSniff`
- `SlevomatCodingStandard\Sniffs\Classes\PropertyDeclarationSniff`
- `SlevomatCodingStandard\Sniffs\Classes\PropertySpacingSniff`
- `SlevomatCodingStandard\Sniffs\Classes\RequireMultiLineMethodSignatureSniff`
- `SlevomatCodingStandard\Sniffs\Classes\RequireSelfReferenceSniff`
- `SlevomatCodingStandard\Sniffs\Classes\TraitUseDeclarationSniff`
- `SlevomatCodingStandard\Sniffs\Classes\TraitUseOrderSniff`
- `SlevomatCodingStandard\Sniffs\Classes\UselessLateStaticBindingSniff`
- `SlevomatCodingStandard\Sniffs\Commenting\AnnotationNameSniff`
- `SlevomatCodingStandard\Sniffs\Commenting\EmptyCommentSniff`
- `SlevomatCodingStandard\Sniffs\ControlStructures\DisallowTrailingMultiLineTernaryOperatorSniff`
- `SlevomatCodingStandard\Sniffs\ControlStructures\LanguageConstructWithParenthesesSniff`
- `SlevomatCodingStandard\Sniffs\ControlStructures\NewWithParenthesesSniff`
- `SlevomatCodingStandard\Sniffs\ControlStructures\RequireNullCoalesceEqualOperatorSniff`
- `SlevomatCodingStandard\Sniffs\ControlStructures\RequireNullCoalesceOperatorSniff`
- `SlevomatCodingStandard\Sniffs\Exceptions\RequireNonCapturingCatchSniff`
- `SlevomatCodingStandard\Sniffs\Functions\ArrowFunctionDeclarationSniff`
- `SlevomatCodingStandard\Sniffs\Functions\NamedArgumentSpacingSniff`
- `SlevomatCodingStandard\Sniffs\Functions\RequireTrailingCommaInCallSniff`
- `SlevomatCodingStandard\Sniffs\Functions\RequireTrailingCommaInClosureUseSniff`
- `SlevomatCodingStandard\Sniffs\Functions\RequireTrailingCommaInDeclarationSniff`
- `SlevomatCodingStandard\Sniffs\Functions\UnusedInheritedVariablePassedToClosureSniff`
- `SlevomatCodingStandard\Sniffs\Namespaces\NamespaceSpacingSniff`
- `SlevomatCodingStandard\Sniffs\Operators\NegationOperatorSpacingSniff`
- `SlevomatCodingStandard\Sniffs\Operators\RequireCombinedAssignmentOperatorSniff`
- `SlevomatCodingStandard\Sniffs\Operators\SpreadOperatorSpacingSniff`
- `SlevomatCodingStandard\Sniffs\PHP\DisallowDirectMagicInvokeCallSniff`
- `SlevomatCodingStandard\Sniffs\PHP\ReferenceSpacingSniff`
- `SlevomatCodingStandard\Sniffs\PHP\RequireNowdocSniff`
- `SlevomatCodingStandard\Sniffs\PHP\ShortListSniff`
- `SlevomatCodingStandard\Sniffs\PHP\UselessSemicolonSniff`
- `SlevomatCodingStandard\Sniffs\TypeHints\LongTypeHintsSniff`
- `SlevomatCodingStandard\Sniffs\TypeHints\NullableTypeForNullDefaultValueSniff`
- `SlevomatCodingStandard\Sniffs\TypeHints\ParameterTypeHintSpacingSniff`
- `SlevomatCodingStandard\Sniffs\TypeHints\RequireTrailingCommaInArrayShapeSniff`
- `SlevomatCodingStandard\Sniffs\TypeHints\ReturnTypeHintSpacingSniff`
- `SlevomatCodingStandard\Sniffs\Variables\UselessVariableSniff`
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
2. Register it in `src/rules/mod.rs`. If it can change what code does, let `is_risky` return true.
3. Run `bin/blink-cases.sh` (needs `go` and `jq`): it adds every source in blink's tests for the rule, with blink's result, to `tests/blink_cases.rs`.
4. Extend the mutation in `bin/parity.sh` so the rule has work to do.

## Checks

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
bin/parity.sh [--mutate] <dir>...   # blink vs ecs-rust, byte-exact
```
