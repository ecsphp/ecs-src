//! Docblock parity with PHP ECS; the expected code comes from PHP ECS.

use ecs_rust::ecs_config::read;
use ecs_rust::stream::Stream;

fn fix(rules: &[(&str, &str)], code: &str) -> String {
    let rules: Vec<String> = rules
        .iter()
        .map(|(class, config)| {
            format!(
                r#"{{"class": "{}", "config": {config}}}"#,
                class.replace('\\', "\\\\")
            )
        })
        .collect();
    let config = read(&format!(r#"{{"rules": [{}]}}"#, rules.join(", "))).unwrap();
    assert!(config.ignored_options.is_empty());
    let mut s = Stream::from_source(code.as_bytes());
    for fixer in &config.fixers {
        let _ = fixer.is_candidate(&s) && fixer.fix(&mut s);
    }
    String::from_utf8(s.render()).unwrap()
}

#[test]
fn unused_param_goes_with_its_description() {
    assert_eq!(
        fix(
            &[(
                r"PhpCsFixer\Fixer\Phpdoc\NoSuperfluousPhpdocTagsFixer",
                r#"{"allow_mixed": true, "remove_inheritdoc": true}"#
            )],
            r#"<?php

class A
{
    /**
     * Resets.
     *
     * @param bool $shutdown Whether the container
     *                       is being shut down
     *
     * Trailing text of the annotation.
     *
     * @param int $kept Kept
     */
    public function reset(int $kept /* bool $shutdown = false */): void
    {
    }
}
"#,
        ),
        r#"<?php

class A
{
    /**
     * Resets.
     *
     *
     * @param int $kept Kept
     */
    public function reset(int $kept /* bool $shutdown = false */): void
    {
    }
}
"#
    );
}

#[test]
fn superfluous_tags_look_past_comments_and_keep_described_inheritdoc() {
    assert_eq!(
        fix(
            &[(
                r"PhpCsFixer\Fixer\Phpdoc\NoSuperfluousPhpdocTagsFixer",
                r#"{"allow_mixed": true, "remove_inheritdoc": true}"#
            )],
            r#"<?php

interface A
{
    /**
     * @param string|null $ack Gone
     */
    // public function __invoke(?string $ack = null);

    /**
     * Flushes.
     */
    public function flush(bool $force): void;

    /**
     * {@inheritdoc}
     *
     * Calling it is required by {@see parent::run()}.
     */
    public function run(): void;

    /**
     * {@inheritdoc}
     *
     * @return void
     */
    public function stop();
}
"#,
        ),
        r#"<?php

interface A
{
    /**
     */
    // public function __invoke(?string $ack = null);

    /**
     * Flushes.
     */
    public function flush(bool $force): void;

    /**
     * {@inheritdoc}
     *
     * Calling it is required by {@see parent::run()}.
     */
    public function run(): void;

    /**
     *
     *
     * @return void
     */
    public function stop();
}
"#
    );
}

#[test]
fn annotation_remove_takes_the_text_after_the_tag() {
    assert_eq!(
        fix(
            &[(
                r"PhpCsFixer\Fixer\Phpdoc\GeneralPhpdocAnnotationRemoveFixer",
                r#"{"annotations": ["author"]}"#
            )],
            r#"<?php

/**
 * @author Jane Doe <jane@example.com>
 *
 * Original idea by John
 *
 * @experimental
 */
final class A
{
}

/**
 * @author Jane Doe <jane@example.com>
 *
 * Original idea by John
 */
final class B
{
}
"#,
        ),
        r#"<?php

/**
 *
 * @experimental
 */
final class A
{
}

/**
 */
final class B
{
}
"#
    );
}

#[test]
fn line_span_covers_anonymous_classes_in_functions() {
    assert_eq!(
        fix(
            &[(r"PhpCsFixer\Fixer\Phpdoc\PhpdocLineSpanFixer", r#"{}"#)],
            r#"<?php

class A
{
    public function x()
    {
        /** @var int $a */
        $a = 1;
        $h = new class implements Foo {
            /** @var resource|null */
            public $handle;

            public function y()
            {
                /** @var int $b */
                $b = 2;
            }
        };

        return new
            /** @extends \ArrayIterator<string, mixed> */
            class($a) extends \ArrayIterator {
            };
    }
}
"#,
        ),
        r#"<?php

class A
{
    public function x()
    {
        /** @var int $a */
        $a = 1;
        $h = new class implements Foo {
            /**
             * @var resource|null
             */
            public $handle;

            public function y()
            {
                /** @var int $b */
                $b = 2;
            }
        };

        return new
            /**
             * @extends \ArrayIterator<string, mixed>
             */
            class($a) extends \ArrayIterator {
            };
    }
}
"#
    );
}

#[test]
fn edited_comment_turns_into_a_docblock() {
    assert_eq!(
        fix(
            &[
                (
                    r"Symplify\CodingStandard\Fixer\Commenting\RemoveUselessDefaultCommentFixer",
                    r#"{}"#
                ),
                (
                    r"PhpCsFixer\Fixer\Phpdoc\AlignMultilineCommentFixer",
                    r#"{}"#
                ),
                (
                    r"PhpCsFixer\Fixer\Phpdoc\NoBlankLinesAfterPhpdocFixer",
                    r#"{}"#
                )
            ],
            r#"<?php

class A
{
    public function x()
    {
        /* -- RFC 5322

            path = ([CFWS] "<" ">")
         */

        $header = 1;
    }
}
"#,
        ),
        r#"<?php

class A
{
    public function x()
    {
        /* -- RFC 5322
         * path = ([CFWS] "<" ">")
         */
        $header = 1;
    }
}
"#
    );
}

#[test]
fn fixers_of_one_priority_run_in_config_order() {
    assert_eq!(
        fix(
            &[
                (
                    r"Symplify\CodingStandard\Fixer\Commenting\SingleLineInlineVarDocBlockFixer",
                    r#"{}"#
                ),
                (
                    r"Symplify\CodingStandard\Fixer\Commenting\AddMissingVarNameFixer",
                    r#"{}"#
                )
            ],
            r#"<?php

class A
{
    public function x($context)
    {
        /**
         * @var callable|null
         */
        $callback = $context['callback'] ?? null;

        return $callback;
    }
}
"#,
        ),
        r#"<?php

class A
{
    public function x($context)
    {
        /** @var callable|null $callback */
        $callback = $context['callback'] ?? null;

        return $callback;
    }
}
"#
    );
}

#[test]
fn a_fixer_runs_each_time_the_config_lists_it() {
    assert_eq!(
        fix(
            &[
                (
                    r"Symplify\CodingStandard\Fixer\Commenting\AddMissingVarNameFixer",
                    r#"{}"#
                ),
                (
                    r"Symplify\CodingStandard\Fixer\Commenting\SingleLineInlineVarDocBlockFixer",
                    r#"{}"#
                ),
                (
                    r"Symplify\CodingStandard\Fixer\Commenting\AddMissingVarNameFixer",
                    r#"{}"#
                )
            ],
            r#"<?php

class A
{
    public function x($context)
    {
        /**
         * @var callable|null
         */
        $callback = $context['callback'] ?? null;

        return $callback;
    }
}
"#,
        ),
        r#"<?php

class A
{
    public function x($context)
    {
        /** @var callable|null $callback */
        $callback = $context['callback'] ?? null;

        return $callback;
    }
}
"#
    );
}
