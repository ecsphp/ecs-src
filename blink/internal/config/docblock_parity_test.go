package config

import (
	"strings"
	"testing"

	"github.com/ecsphp/ecs-src/blink/internal/fixer"
	"github.com/ecsphp/ecs-src/blink/internal/lexer"
	"github.com/ecsphp/ecs-src/blink/internal/tokens"
)

// Docblock parity with PHP ECS; the expected code comes from PHP ECS.

type configuredRule struct {
	class  string
	config string
}

func fixWithECSRules(t *testing.T, rules []configuredRule, src string) string {
	t.Helper()
	entries := make([]string, len(rules))
	for i, r := range rules {
		entries[i] = `{"class": "` + esc(r.class) + `", "config": ` + r.config + `}`
	}
	c, _, err := LoadECS(writeECS(t, `{"rules": [`+strings.Join(entries, ", ")+`]}`))
	if err != nil {
		t.Fatal(err)
	}
	s := tokens.New(lexer.Lex(src))
	for _, f := range c.Rules {
		if candidate, ok := f.(fixer.Candidate); ok && !candidate.IsCandidate(s) {
			continue
		}
		f.Fix(s)
		s.ClearEmptyTokens()
	}
	return s.Render()
}

func TestDocblockParityUnusedParamGoesWithItsDescription(t *testing.T) {
	got := fixWithECSRules(t, []configuredRule{
		{`PhpCsFixer\Fixer\Phpdoc\NoSuperfluousPhpdocTagsFixer`, `{"allow_mixed": true, "remove_inheritdoc": true}`},
	}, `<?php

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
`)
	if want := `<?php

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
`; got != want {
		t.Fatalf("got:\n%s\nwant:\n%s", got, want)
	}
}

func TestDocblockParitySuperfluousTagsLookPastCommentsAndKeepDescribedInheritdoc(t *testing.T) {
	got := fixWithECSRules(t, []configuredRule{
		{`PhpCsFixer\Fixer\Phpdoc\NoSuperfluousPhpdocTagsFixer`, `{"allow_mixed": true, "remove_inheritdoc": true}`},
	}, `<?php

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
`)
	if want := `<?php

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
`; got != want {
		t.Fatalf("got:\n%s\nwant:\n%s", got, want)
	}
}

func TestDocblockParityAnnotationRemoveTakesTheTextAfterTheTag(t *testing.T) {
	got := fixWithECSRules(t, []configuredRule{
		{`PhpCsFixer\Fixer\Phpdoc\GeneralPhpdocAnnotationRemoveFixer`, `{"annotations": ["author"]}`},
	}, `<?php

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
`)
	if want := `<?php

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
`; got != want {
		t.Fatalf("got:\n%s\nwant:\n%s", got, want)
	}
}

func TestDocblockParityLineSpanCoversAnonymousClassesInFunctions(t *testing.T) {
	got := fixWithECSRules(t, []configuredRule{
		{`PhpCsFixer\Fixer\Phpdoc\PhpdocLineSpanFixer`, `{}`},
	}, `<?php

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
`)
	if want := `<?php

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
`; got != want {
		t.Fatalf("got:\n%s\nwant:\n%s", got, want)
	}
}

func TestDocblockParityEditedCommentTurnsIntoADocblock(t *testing.T) {
	got := fixWithECSRules(t, []configuredRule{
		{`Symplify\CodingStandard\Fixer\Commenting\RemoveUselessDefaultCommentFixer`, `{}`},
		{`PhpCsFixer\Fixer\Phpdoc\AlignMultilineCommentFixer`, `{}`},
		{`PhpCsFixer\Fixer\Phpdoc\NoBlankLinesAfterPhpdocFixer`, `{}`},
	}, `<?php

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
`)
	if want := `<?php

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
`; got != want {
		t.Fatalf("got:\n%s\nwant:\n%s", got, want)
	}
}

func TestDocblockParityFixersOfOnePriorityRunInConfigOrder(t *testing.T) {
	got := fixWithECSRules(t, []configuredRule{
		{`Symplify\CodingStandard\Fixer\Commenting\SingleLineInlineVarDocBlockFixer`, `{}`},
		{`Symplify\CodingStandard\Fixer\Commenting\AddMissingVarNameFixer`, `{}`},
	}, `<?php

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
`)
	if want := `<?php

class A
{
    public function x($context)
    {
        /** @var callable|null $callback */
        $callback = $context['callback'] ?? null;

        return $callback;
    }
}
`; got != want {
		t.Fatalf("got:\n%s\nwant:\n%s", got, want)
	}
}

func TestDocblockParityAFixerRunsEachTimeTheConfigListsIt(t *testing.T) {
	got := fixWithECSRules(t, []configuredRule{
		{`Symplify\CodingStandard\Fixer\Commenting\AddMissingVarNameFixer`, `{}`},
		{`Symplify\CodingStandard\Fixer\Commenting\SingleLineInlineVarDocBlockFixer`, `{}`},
		{`Symplify\CodingStandard\Fixer\Commenting\AddMissingVarNameFixer`, `{}`},
	}, `<?php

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
`)
	if want := `<?php

class A
{
    public function x($context)
    {
        /** @var callable|null $callback */
        $callback = $context['callback'] ?? null;

        return $callback;
    }
}
`; got != want {
		t.Fatalf("got:\n%s\nwant:\n%s", got, want)
	}
}
