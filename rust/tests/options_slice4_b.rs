//! Options of Slevomat sniffs; the expected code and errors come from blink.

use std::path::Path;

use ecs_rust::ecs_config::read;
use ecs_rust::fixer::Fixer;
use ecs_rust::runner::find_errors;
use ecs_rust::stream::Stream;

fn configured(class: &str, config: &str) -> Vec<Box<dyn Fixer>> {
    let json = format!(
        r#"{{"rules": [{{"class": {}, "config": {config}}}]}}"#,
        json_string(class)
    );
    let config = read(&json).unwrap();
    assert!(config.config_ignored.is_empty());
    config.fixers
}

fn fix(class: &str, config: &str, code: &str) -> String {
    let mut s = Stream::from_source(code.as_bytes());
    for fixer in &configured(class, config) {
        let _ = fixer.is_candidate(&s) && fixer.fix(&mut s);
    }
    String::from_utf8(s.render()).unwrap()
}

/// The lines of the errors of the sniff.
fn error_lines(class: &str, config: &str, code: &str) -> Vec<usize> {
    let errors = find_errors(
        &configured(class, config),
        code.as_bytes(),
        Path::new("a.php"),
    );
    errors.iter().map(|e| e.line).collect()
}

fn json_string(v: &str) -> String {
    format!("\"{}\"", v.replace('\\', "\\\\"))
}

#[test]
fn modern_class_name_reference_not_on_objects() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\ModernClassNameReferenceSniff"#,
            r#"{"enableOnObjects": false}"#,
            r#"<?php
final class A extends B
{
    public function x($o)
    {
        echo get_class($o);
        echo get_class($this);
        echo get_class();
        echo __CLASS__;
    }
}
"#,
        ),
        r#"<?php
final class A extends B
{
    public function x($o)
    {
        echo get_class($o);
        echo static::class;
        echo self::class;
        echo self::class;
    }
}
"#
    );
}

#[test]
fn modern_class_name_reference_on_objects() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\ModernClassNameReferenceSniff"#,
            r#"{"enableOnObjects": true}"#,
            r#"<?php
final class A extends B
{
    public function x($o)
    {
        echo get_class($o);
        echo get_class($this);
        echo get_class();
        echo __CLASS__;
    }
}
"#,
        ),
        r#"<?php
final class A extends B
{
    public function x($o)
    {
        echo $o::class;
        echo static::class;
        echo self::class;
        echo self::class;
    }
}
"#
    );
}

#[test]
fn multi_line_signature_min_line_length() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\RequireMultiLineMethodSignatureSniff"#,
            r#"{"minLineLength": 40}"#,
            r#"<?php
class A
{
    public function __construct(private int $a, string $b)
    {
    }

    public function testShort($a, $b)
    {
    }

    public function attr(#[Foo] $a);

    public function none()
    {
    }
}

function free($a, $b, $c) {}
"#,
        ),
        r#"<?php
class A
{
    public function __construct(
		private int $a,
		string $b
	)
    {
    }

    public function testShort($a, $b)
    {
    }

    public function attr(#[Foo] $a);

    public function none()
    {
    }
}

function free($a, $b, $c) {}
"#
    );
}

#[test]
fn multi_line_signature_always() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\RequireMultiLineMethodSignatureSniff"#,
            r#"{"minLineLength": 0}"#,
            r#"<?php
class A
{
    public function __construct(private int $a, string $b)
    {
    }

    public function testShort($a, $b)
    {
    }

    public function attr(#[Foo] $a);

    public function none()
    {
    }
}

function free($a, $b, $c) {}
"#,
        ),
        r#"<?php
class A
{
    public function __construct(
		private int $a,
		string $b
	)
    {
    }

    public function testShort(
		$a,
		$b
	)
    {
    }

    public function attr(
		#[Foo] $a
	);

    public function none()
    {
    }
}

function free($a, $b, $c) {}
"#
    );
}

#[test]
fn multi_line_signature_min_parameters_count() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\RequireMultiLineMethodSignatureSniff"#,
            r#"{"minParametersCount": 2}"#,
            r#"<?php
class A
{
    public function __construct(private int $a, string $b)
    {
    }

    public function testShort($a, $b)
    {
    }

    public function attr(#[Foo] $a);

    public function none()
    {
    }
}

function free($a, $b, $c) {}
"#,
        ),
        r#"<?php
class A
{
    public function __construct(
		private int $a,
		string $b
	)
    {
    }

    public function testShort(
		$a,
		$b
	)
    {
    }

    public function attr(#[Foo] $a);

    public function none()
    {
    }
}

function free($a, $b, $c) {}
"#
    );
}

#[test]
fn multi_line_signature_both_limits_fix_nothing() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\RequireMultiLineMethodSignatureSniff"#,
            r#"{"minLineLength": 0, "minParametersCount": 1}"#,
            r#"<?php
class A
{
    public function __construct(private int $a, string $b)
    {
    }

    public function testShort($a, $b)
    {
    }

    public function attr(#[Foo] $a);

    public function none()
    {
    }
}

function free($a, $b, $c) {}
"#,
        ),
        r#"<?php
class A
{
    public function __construct(private int $a, string $b)
    {
    }

    public function testShort($a, $b)
    {
    }

    public function attr(#[Foo] $a);

    public function none()
    {
    }
}

function free($a, $b, $c) {}
"#
    );
}

#[test]
fn multi_line_signature_with_promoted_properties() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\RequireMultiLineMethodSignatureSniff"#,
            r#"{"withPromotedProperties": true}"#,
            r#"<?php
class A
{
    public function __construct(private int $a, string $b)
    {
    }

    public function testShort($a, $b)
    {
    }

    public function attr(#[Foo] $a);

    public function none()
    {
    }
}

function free($a, $b, $c) {}
"#,
        ),
        r#"<?php
class A
{
    public function __construct(
		private int $a,
		string $b
	)
    {
    }

    public function testShort($a, $b)
    {
    }

    public function attr(#[Foo] $a);

    public function none()
    {
    }
}

function free($a, $b, $c) {}
"#
    );
}

#[test]
fn multi_line_signature_with_parameters_with_attributes() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\RequireMultiLineMethodSignatureSniff"#,
            r#"{"withParametersWithAttributes": true}"#,
            r#"<?php
class A
{
    public function __construct(private int $a, string $b)
    {
    }

    public function testShort($a, $b)
    {
    }

    public function attr(#[Foo] $a);

    public function none()
    {
    }
}

function free($a, $b, $c) {}
"#,
        ),
        r#"<?php
class A
{
    public function __construct(private int $a, string $b)
    {
    }

    public function testShort($a, $b)
    {
    }

    public function attr(
		#[Foo] $a
	);

    public function none()
    {
    }
}

function free($a, $b, $c) {}
"#
    );
}

#[test]
fn multi_line_signature_included_patterns() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\RequireMultiLineMethodSignatureSniff"#,
            r#"{"minLineLength": 0, "includedMethodPatterns": ["/^test/"]}"#,
            r#"<?php
class A
{
    public function __construct(private int $a, string $b)
    {
    }

    public function testShort($a, $b)
    {
    }

    public function attr(#[Foo] $a);

    public function none()
    {
    }
}

function free($a, $b, $c) {}
"#,
        ),
        r#"<?php
class A
{
    public function __construct(private int $a, string $b)
    {
    }

    public function testShort(
		$a,
		$b
	)
    {
    }

    public function attr(#[Foo] $a);

    public function none()
    {
    }
}

function free($a, $b, $c) {}
"#
    );
}

#[test]
fn multi_line_signature_excluded_patterns() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\RequireMultiLineMethodSignatureSniff"#,
            r#"{"minLineLength": 0, "excludedMethodPatterns": ["/^TEST/i", "/^__/"]}"#,
            r#"<?php
class A
{
    public function __construct(private int $a, string $b)
    {
    }

    public function testShort($a, $b)
    {
    }

    public function attr(#[Foo] $a);

    public function none()
    {
    }
}

function free($a, $b, $c) {}
"#,
        ),
        r#"<?php
class A
{
    public function __construct(private int $a, string $b)
    {
    }

    public function testShort($a, $b)
    {
    }

    public function attr(
		#[Foo] $a
	);

    public function none()
    {
    }
}

function free($a, $b, $c) {}
"#
    );
}

#[test]
fn multi_line_signature_invalid_pattern_fixes_nothing() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\RequireMultiLineMethodSignatureSniff"#,
            r#"{"minLineLength": 0, "excludedMethodPatterns": ["bad"]}"#,
            r#"<?php
class A
{
    public function __construct(private int $a, string $b)
    {
    }

    public function testShort($a, $b)
    {
    }

    public function attr(#[Foo] $a);

    public function none()
    {
    }
}

function free($a, $b, $c) {}
"#,
        ),
        r#"<?php
class A
{
    public function __construct(private int $a, string $b)
    {
    }

    public function testShort($a, $b)
    {
    }

    public function attr(#[Foo] $a);

    public function none()
    {
    }
}

function free($a, $b, $c) {}
"#
    );
}

#[test]
fn single_line_signature_max_line_length() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\RequireSingleLineMethodSignatureSniff"#,
            r#"{"maxLineLength": 40}"#,
            r#"<?php
class A
{
    public function a(
        $a,
        $b
    ) {
    }

    public function testB(
        int $a
    ): void;

    public function longOne(
        string $aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
        string $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
        string $cccccccccccccccccccccccccccccccccccccccc
    ): void {
    }
}
"#,
        ),
        r#"<?php
class A
{
	public function a($a, $b) {
    }

	public function testB(int $a): void;

    public function longOne(
        string $aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
        string $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
        string $cccccccccccccccccccccccccccccccccccccccc
    ): void {
    }
}
"#
    );
}

#[test]
fn single_line_signature_any_length() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\RequireSingleLineMethodSignatureSniff"#,
            r#"{"maxLineLength": 0}"#,
            r#"<?php
class A
{
    public function a(
        $a,
        $b
    ) {
    }

    public function testB(
        int $a
    ): void;

    public function longOne(
        string $aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
        string $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
        string $cccccccccccccccccccccccccccccccccccccccc
    ): void {
    }
}
"#,
        ),
        r#"<?php
class A
{
	public function a($a, $b) {
    }

	public function testB(int $a): void;

	public function longOne(string $aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa, string $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb, string $cccccccccccccccccccccccccccccccccccccccc): void {
    }
}
"#
    );
}

#[test]
fn single_line_signature_included_patterns() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\RequireSingleLineMethodSignatureSniff"#,
            r#"{"includedMethodPatterns": ["/^test/"]}"#,
            r#"<?php
class A
{
    public function a(
        $a,
        $b
    ) {
    }

    public function testB(
        int $a
    ): void;

    public function longOne(
        string $aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
        string $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
        string $cccccccccccccccccccccccccccccccccccccccc
    ): void {
    }
}
"#,
        ),
        r#"<?php
class A
{
    public function a(
        $a,
        $b
    ) {
    }

	public function testB(int $a): void;

    public function longOne(
        string $aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
        string $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
        string $cccccccccccccccccccccccccccccccccccccccc
    ): void {
    }
}
"#
    );
}

#[test]
fn single_line_signature_excluded_patterns() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\RequireSingleLineMethodSignatureSniff"#,
            r#"{"excludedMethodPatterns": ["/^test/", "/One$/"]}"#,
            r#"<?php
class A
{
    public function a(
        $a,
        $b
    ) {
    }

    public function testB(
        int $a
    ): void;

    public function longOne(
        string $aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
        string $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
        string $cccccccccccccccccccccccccccccccccccccccc
    ): void {
    }
}
"#,
        ),
        r#"<?php
class A
{
	public function a($a, $b) {
    }

    public function testB(
        int $a
    ): void;

    public function longOne(
        string $aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
        string $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
        string $cccccccccccccccccccccccccccccccccccccccc
    ): void {
    }
}
"#
    );
}

#[test]
fn single_line_signature_invalid_pattern_fixes_nothing() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\RequireSingleLineMethodSignatureSniff"#,
            r#"{"includedMethodPatterns": ["/(?<=a)b/"]}"#,
            r#"<?php
class A
{
    public function a(
        $a,
        $b
    ) {
    }

    public function testB(
        int $a
    ): void;

    public function longOne(
        string $aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
        string $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
        string $cccccccccccccccccccccccccccccccccccccccc
    ): void {
    }
}
"#,
        ),
        r#"<?php
class A
{
    public function a(
        $a,
        $b
    ) {
    }

    public function testB(
        int $a
    ): void;

    public function longOne(
        string $aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
        string $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
        string $cccccccccccccccccccccccccccccccccccccccc
    ): void {
    }
}
"#
    );
}

#[test]
fn annotation_name_configured() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Commenting\AnnotationNameSniff"#,
            r#"{"annotations": ["@Foo", "orm\\Column", "inheritDoc", "foo"]}"#,
            r#"<?php
namespace App;

use Lib\Orm;

/**
 * @FOO bar
 * @orm\column
 * @Return int
 * {@Foo} text
 */
function a($a) {}

/** @foo {@FOO} */
class X {}

/**
 * Text {@Foo} and {@INHERITDOC}.
 */
class Y {}
"#,
        ),
        r#"<?php
namespace App;

use Lib\Orm;

/**
 * @FOO bar
 * @orm\column
 * @Return int
 * {@foo} text
 */
function a($a) {}

/** @foo {@foo} */
class X {}

/**
 * Text {@foo} and {@inheritDoc}.
 */
class Y {}
"#
    );
}

#[test]
fn annotation_name_other_names() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Commenting\AnnotationNameSniff"#,
            r#"{"annotations": ["return", "Orm\\Column", " "]}"#,
            r#"<?php
namespace App;

use Lib\Orm;

/**
 * @FOO bar
 * @orm\column
 * @Return int
 * {@Foo} text
 */
function a($a) {}

/** @foo {@FOO} */
class X {}

/**
 * Text {@Foo} and {@INHERITDOC}.
 */
class Y {}
"#,
        ),
        r#"<?php
namespace App;

use Lib\Orm;

/**
 * @FOO bar
 * @orm\column
 * @Return int
 * {@Foo} text
 */
function a($a) {}

/** @foo {@FOO} */
class X {}

/**
 * Text {@Foo} and {@INHERITDOC}.
 */
class Y {}
"#
    );
}

#[test]
fn annotation_name_no_names() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Commenting\AnnotationNameSniff"#,
            r#"{"annotations": []}"#,
            r#"<?php
namespace App;

use Lib\Orm;

/**
 * @FOO bar
 * @orm\column
 * @Return int
 * {@Foo} text
 */
function a($a) {}

/** @foo {@FOO} */
class X {}

/**
 * Text {@Foo} and {@INHERITDOC}.
 */
class Y {}
"#,
        ),
        r#"<?php
namespace App;

use Lib\Orm;

/**
 * @FOO bar
 * @orm\column
 * @Return int
 * {@Foo} text
 */
function a($a) {}

/** @foo {@FOO} */
class X {}

/**
 * Text {@Foo} and {@INHERITDOC}.
 */
class Y {}
"#
    );
}

#[test]
fn doc_comment_spacing_before_first_content() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Commenting\DocCommentSpacingSniff"#,
            r#"{"linesCountBeforeFirstContent": 1}"#,
            r#"<?php
class A
{
    /**
     * Description.
     * @param int $a
     * @param int $b
     *
     * @return int
     * @throws \Exception
     *
     *
     * @see foo
     * @phpstan-param int $a
     * @ORM\Column
     */
    public function a($a, $b) {}

    /**
     *
     * @return int
     * @param int $a
     *
     */
    public function b($a) {}
}
"#,
        ),
        r#"<?php
class A
{
    /**
	 *
	 * Description.
	 *
	 * @param int $a
     * @param int $b
	 * @return int
     * @throws \Exception
	 * @see foo
     * @phpstan-param int $a
     * @ORM\Column
     */
    public function a($a, $b) {}

    /**
     *
     * @return int
     * @param int $a
	 */
    public function b($a) {}
}
"#
    );
}

#[test]
fn doc_comment_spacing_between_description_and_annotations() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Commenting\DocCommentSpacingSniff"#,
            r#"{"linesCountBetweenDescriptionAndAnnotations": 2}"#,
            r#"<?php
class A
{
    /**
     * Description.
     * @param int $a
     * @param int $b
     *
     * @return int
     * @throws \Exception
     *
     *
     * @see foo
     * @phpstan-param int $a
     * @ORM\Column
     */
    public function a($a, $b) {}

    /**
     *
     * @return int
     * @param int $a
     *
     */
    public function b($a) {}
}
"#,
        ),
        r#"<?php
class A
{
    /**
     * Description.
	 *
	 *
	 * @param int $a
     * @param int $b
	 * @return int
     * @throws \Exception
	 * @see foo
     * @phpstan-param int $a
     * @ORM\Column
     */
    public function a($a, $b) {}

    /**
	 * @return int
     * @param int $a
	 */
    public function b($a) {}
}
"#
    );
}

#[test]
fn doc_comment_spacing_between_different_annotations_types() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Commenting\DocCommentSpacingSniff"#,
            r#"{"linesCountBetweenDifferentAnnotationsTypes": 1}"#,
            r#"<?php
class A
{
    /**
     * Description.
     * @param int $a
     * @param int $b
     *
     * @return int
     * @throws \Exception
     *
     *
     * @see foo
     * @phpstan-param int $a
     * @ORM\Column
     */
    public function a($a, $b) {}

    /**
     *
     * @return int
     * @param int $a
     *
     */
    public function b($a) {}
}
"#,
        ),
        r#"<?php
class A
{
    /**
     * Description.
	 *
	 * @param int $a
     * @param int $b
     *
     * @return int
	 *
	 * @throws \Exception
	 *
	 * @see foo
	 *
	 * @phpstan-param int $a
	 *
	 * @ORM\Column
     */
    public function a($a, $b) {}

    /**
	 * @return int
	 *
	 * @param int $a
	 */
    public function b($a) {}
}
"#
    );
}

#[test]
fn doc_comment_spacing_after_last_content() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Commenting\DocCommentSpacingSniff"#,
            r#"{"linesCountAfterLastContent": 1}"#,
            r#"<?php
class A
{
    /**
     * Description.
     * @param int $a
     * @param int $b
     *
     * @return int
     * @throws \Exception
     *
     *
     * @see foo
     * @phpstan-param int $a
     * @ORM\Column
     */
    public function a($a, $b) {}

    /**
     *
     * @return int
     * @param int $a
     *
     */
    public function b($a) {}
}
"#,
        ),
        r#"<?php
class A
{
    /**
     * Description.
	 *
	 * @param int $a
     * @param int $b
	 * @return int
     * @throws \Exception
	 * @see foo
     * @phpstan-param int $a
     * @ORM\Column
	 *
	 */
    public function a($a, $b) {}

    /**
	 * @return int
     * @param int $a
     *
     */
    public function b($a) {}
}
"#
    );
}

#[test]
fn doc_comment_spacing_annotations_groups() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Commenting\DocCommentSpacingSniff"#,
            r#"{"annotationsGroups": ["@param,@return", "@throws, @see ,", "@phpstan-,@ORM\\"]}"#,
            r#"<?php
class A
{
    /**
     * Description.
     * @param int $a
     * @param int $b
     *
     * @return int
     * @throws \Exception
     *
     *
     * @see foo
     * @phpstan-param int $a
     * @ORM\Column
     */
    public function a($a, $b) {}

    /**
     *
     * @return int
     * @param int $a
     *
     */
    public function b($a) {}
}
"#,
        ),
        r#"<?php
class A
{
    /**
     * Description.
	 *
	 * @param int $a
	 * @param int $b
	 * @return int
	 *
	 * @throws \Exception
	 * @see foo
	 *
	 * @phpstan-param int $a
	 * @ORM\Column
     */
    public function a($a, $b) {}

    /**
	 * @param int $a
	 * @return int
	 */
    public function b($a) {}
}
"#
    );
}

#[test]
fn doc_comment_spacing_between_annotations_groups() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Commenting\DocCommentSpacingSniff"#,
            r#"{"annotationsGroups": ["@return", "@param"], "linesCountBetweenAnnotationsGroups": 2}"#,
            r#"<?php
class A
{
    /**
     * Description.
     * @param int $a
     * @param int $b
     *
     * @return int
     * @throws \Exception
     *
     *
     * @see foo
     * @phpstan-param int $a
     * @ORM\Column
     */
    public function a($a, $b) {}

    /**
     *
     * @return int
     * @param int $a
     *
     */
    public function b($a) {}
}
"#,
        ),
        r#"<?php
class A
{
    /**
     * Description.
	 *
	 * @return int
	 *
	 *
	 * @param int $a
	 * @param int $b
	 *
	 *
	 * @throws \Exception
	 * @see foo
	 * @phpstan-param int $a
	 * @ORM\Column
     */
    public function a($a, $b) {}

    /**
	 * @return int
	 *
	 *
	 * @param int $a
	 */
    public function b($a) {}
}
"#
    );
}

#[test]
fn inline_doc_comment_declaration_above_return() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Commenting\InlineDocCommentDeclarationSniff"#,
            r#"{"allowDocCommentAboveReturn": true}"#,
            r#"<?php
function a() {
    /* @var $a int */
    $a = 1;
    /** @var $b string */
    $b = '';
    /** @var $c string */
    return $c;
    /* @var $d string */
    return $d;
}
"#,
        ),
        r#"<?php
function a() {
    /** @var int $a */
    $a = 1;
    /** @var string $b */
    $b = '';
    /** @var $c string */
    return $c;
    /** @var $d string */
    return $d;
}
"#
    );
}

#[test]
fn inline_doc_comment_declaration_not_above_return() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Commenting\InlineDocCommentDeclarationSniff"#,
            r#"{"allowDocCommentAboveReturn": false}"#,
            r#"<?php
function a() {
    /* @var $a int */
    $a = 1;
    /** @var $b string */
    $b = '';
    /** @var $c string */
    return $c;
    /* @var $d string */
    return $d;
}
"#,
        ),
        r#"<?php
function a() {
    /** @var int $a */
    $a = 1;
    /** @var string $b */
    $b = '';
    /** @var string $c */
    return $c;
    /** @var string $d */
    return $d;
}
"#
    );
}

#[test]
fn throws_annotations_order_case_sensitive() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Commenting\ThrowsAnnotationsOrderSniff"#,
            r#"{"caseSensitive": true}"#,
            r#"<?php
class A
{
    /**
     * @throws b
     * @throws A
     * @throws \Foo\Zed
     * @throws \Foo\abc
     * @throws C
     */
    public function a() {}
}
"#,
        ),
        r#"<?php
class A
{
    /**
     * @throws A
	 * @throws C
	 * @throws \Foo\Zed
	 * @throws \Foo\abc
	 * @throws b
     */
    public function a() {}
}
"#
    );
}

#[test]
fn throws_annotations_order_case_insensitive() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Commenting\ThrowsAnnotationsOrderSniff"#,
            r#"{"caseSensitive": false}"#,
            r#"<?php
class A
{
    /**
     * @throws b
     * @throws A
     * @throws \Foo\Zed
     * @throws \Foo\abc
     * @throws C
     */
    public function a() {}
}
"#,
        ),
        r#"<?php
class A
{
    /**
     * @throws A
	 * @throws b
	 * @throws C
	 * @throws \Foo\abc
	 * @throws \Foo\Zed
     */
    public function a() {}
}
"#
    );
}

#[test]
fn useless_function_doc_comment_traversable_type_hints() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Commenting\UselessFunctionDocCommentSniff"#,
            r#"{"traversableTypeHints": ["Doctrine\\Collection", "\\Traversable"]}"#,
            r#"<?php
namespace App;

use Doctrine\Collection;

class A
{
    /**
     * @param Collection $a
     * @return \Traversable
     */
    public function a(Collection $a): \Traversable {}

    /**
     * @param \Doctrine\Collection $a
     * @param Other $b
     */
    public function b(Collection $a, Other $b) {}

    /**
     * @return Other
     */
    public function c(): Other {}
}
"#,
        ),
        r#"<?php
namespace App;

use Doctrine\Collection;

class A
{
    /**
     * @param Collection $a
     * @return \Traversable
     */
    public function a(Collection $a): \Traversable {}

    /**
     * @param \Doctrine\Collection $a
     * @param Other $b
     */
    public function b(Collection $a, Other $b) {}

    public function c(): Other {}
}
"#
    );
}

#[test]
fn useless_function_doc_comment_traversable_in_namespace() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Commenting\UselessFunctionDocCommentSniff"#,
            r#"{"traversableTypeHints": ["\\App\\Other", " "]}"#,
            r#"<?php
namespace App;

use Doctrine\Collection;

class A
{
    /**
     * @param Collection $a
     * @return \Traversable
     */
    public function a(Collection $a): \Traversable {}

    /**
     * @param \Doctrine\Collection $a
     * @param Other $b
     */
    public function b(Collection $a, Other $b) {}

    /**
     * @return Other
     */
    public function c(): Other {}
}
"#,
        ),
        r#"<?php
namespace App;

use Doctrine\Collection;

class A
{
    public function a(Collection $a): \Traversable {}

    /**
     * @param \Doctrine\Collection $a
     * @param Other $b
     */
    public function b(Collection $a, Other $b) {}

    /**
     * @return Other
     */
    public function c(): Other {}
}
"#
    );
}

#[test]
fn assignment_in_condition_ignores_function_calls() {
    assert_eq!(
        error_lines(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\AssignmentInConditionSniff"#,
            r#"{"ignoreAssignmentsInsideFunctionCalls": true}"#,
            r#"<?php
if ($a = 1) {}
if (foo($a = 1)) {}
if ($b && ($a = 1)) {}
if ($b && ($a = 1) && bar($c = 2) && $o->m($d = 3)) {}
if (($x = foo()) === null) {} elseif (($y = 1) && baz($z = [1, ($q = 2)])) {}
do { $a = 1; } while (foo($b = 1));
do { $a = 1; } while ($b = 1);
if (isset($a) && empty($b = 1) && $f($g = 1)) {}
"#,
        ),
        [2, 4, 5, 6, 6, 8, 9, 9]
    );
}

#[test]
fn assignment_in_condition_inside_function_calls() {
    assert_eq!(
        error_lines(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\AssignmentInConditionSniff"#,
            r#"{"ignoreAssignmentsInsideFunctionCalls": false}"#,
            r#"<?php
if ($a = 1) {}
if (foo($a = 1)) {}
if ($b && ($a = 1)) {}
if ($b && ($a = 1) && bar($c = 2) && $o->m($d = 3)) {}
if (($x = foo()) === null) {} elseif (($y = 1) && baz($z = [1, ($q = 2)])) {}
do { $a = 1; } while (foo($b = 1));
do { $a = 1; } while ($b = 1);
if (isset($a) && empty($b = 1) && $f($g = 1)) {}
"#,
        ),
        [2, 3, 4, 5, 6, 6, 7, 8, 9]
    );
}

#[test]
fn disallow_short_ternary_operator_not_fixable() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\DisallowShortTernaryOperatorSniff"#,
            r#"{"fixable": false}"#,
            r#"<?php
$a = $b ?: $c;
"#,
        ),
        r#"<?php
$a = $b ?: $c;
"#
    );
}

#[test]
fn disallow_short_ternary_operator_fixable() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\DisallowShortTernaryOperatorSniff"#,
            r#"{"fixable": true}"#,
            r#"<?php
$a = $b ?: $c;
"#,
        ),
        r#"<?php
$a = $b ? $b : $c;
"#
    );
}

#[test]
fn require_ternary_operator_ignores_multi_line() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\RequireTernaryOperatorSniff"#,
            r#"{"ignoreMultiLine": true}"#,
            r#"<?php
function a($a) {
    if ($a) {
        return 1;
    } else {
        return 2;
    }
    if ($a) {
        return foo(
            1
        );
    } else {
        return 2;
    }
    if ($a) {
        $b = 1;
    } else {
        $b = [
            2,
        ];
    }
}
"#,
        ),
        r#"<?php
function a($a) {
    return $a ? 1 : 2;
    if ($a) {
        return foo(
            1
        );
    } else {
        return 2;
    }
    if ($a) {
        $b = 1;
    } else {
        $b = [
            2,
        ];
    }
}
"#
    );
}

#[test]
fn require_ternary_operator_multi_line() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\RequireTernaryOperatorSniff"#,
            r#"{"ignoreMultiLine": false}"#,
            r#"<?php
function a($a) {
    if ($a) {
        return 1;
    } else {
        return 2;
    }
    if ($a) {
        return foo(
            1
        );
    } else {
        return 2;
    }
    if ($a) {
        $b = 1;
    } else {
        $b = [
            2,
        ];
    }
}
"#,
        ),
        r#"<?php
function a($a) {
    return $a ? 1 : 2;
    return $a ? foo(
            1
        ) : 2;
    $b = $a ? 1 : [
            2,
        ];
}
"#
    );
}

#[test]
fn useless_ternary_operator_assumes_boolean() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\UselessTernaryOperatorSniff"#,
            r#"{"assumeAllConditionExpressionsAreAlreadyBoolean": true}"#,
            r#"<?php
$d = $e ? true : false;
$d = $e->f() ? false : true;
$d = $e === 1 ? false : true;
$d = $e ?: true;
return $a && $b ? false : true;
"#,
        ),
        r#"<?php
$d = $e;
$d = !$e->f();
$d = $e !== 1;
$d = $e;
return !$a || !$b;
"#
    );
}

#[test]
fn useless_ternary_operator_checks_boolean() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\UselessTernaryOperatorSniff"#,
            r#"{"assumeAllConditionExpressionsAreAlreadyBoolean": false}"#,
            r#"<?php
$d = $e ? true : false;
$d = $e->f() ? false : true;
$d = $e === 1 ? false : true;
$d = $e ?: true;
return $a && $b ? false : true;
"#,
        ),
        r#"<?php
$d = $e ? true : false;
$d = $e->f() ? false : true;
$d = $e !== 1;
$d = $e ?: true;
return !$a || !$b;
"#
    );
}
