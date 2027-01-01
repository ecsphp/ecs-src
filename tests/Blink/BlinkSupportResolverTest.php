<?php

declare(strict_types=1);

namespace Symplify\EasyCodingStandard\Tests\Blink;

use PhpCsFixer\Fixer\ArrayNotation\ArraySyntaxFixer;
use PhpCsFixer\Fixer\Casing\LowercaseKeywordsFixer;
use PHPUnit\Framework\TestCase;
use stdClass;
use Symplify\EasyCodingStandard\Blink\BlinkSupportResolver;
use Symplify\EasyCodingStandard\Blink\EcsRustBinaryLocator;
use Symplify\EasyCodingStandard\Blink\Exception\EcsRustBinaryNotFoundException;
use Symplify\EasyCodingStandard\DependencyInjection\SimpleParameterProvider;
use Symplify\EasyCodingStandard\Exception\ShouldNotHappenException;
use Symplify\EasyCodingStandard\FixerRunner\WhitespacesFixerConfigFactory;
use Symplify\EasyCodingStandard\ValueObject\Option;

final class BlinkSupportResolverTest extends TestCase
{
    private BlinkSupportResolver $blinkSupportResolver;

    protected function setUp(): void
    {
        putenv('ECS_BLINK_BIN=' . __DIR__ . '/Source/bin/list-checkers-stub');

        SimpleParameterProvider::setParameter(Option::INDENTATION, Option::INDENTATION_SPACES);
        SimpleParameterProvider::setParameter(Option::LINE_ENDING, "\n");

        $this->blinkSupportResolver = new BlinkSupportResolver(
            new EcsRustBinaryLocator(),
            new WhitespacesFixerConfigFactory()
        );
    }

    protected function tearDown(): void
    {
        putenv('ECS_BLINK_BIN');
        SimpleParameterProvider::reset();

        SimpleParameterProvider::setParameter(Option::INDENTATION, Option::INDENTATION_SPACES);
        SimpleParameterProvider::setParameter(Option::LINE_ENDING, PHP_EOL);
    }

    public function testMissingConfiguredBinaryIsReported(): void
    {
        putenv('ECS_BLINK_BIN');
        SimpleParameterProvider::setParameter(Option::BLINK_BINARY, __DIR__ . '/Source/bin/missing');

        $this->expectException(EcsRustBinaryNotFoundException::class);

        $this->blinkSupportResolver->isFullySupported([
            'rules' => [
                [
                    'class' => LowercaseKeywordsFixer::class,
                    'config' => new stdClass(),
                ],
            ],
        ]);
    }

    public function testFailingConfiguredBinaryIsReported(): void
    {
        putenv('ECS_BLINK_BIN');
        SimpleParameterProvider::setParameter(Option::BLINK_BINARY, __DIR__ . '/Source/bin/failing-stub');

        $this->expectException(ShouldNotHappenException::class);
        $this->expectExceptionMessage('failed to list its rules, exit code 1');

        $this->blinkSupportResolver->isFullySupported($this->createPortedConfigData());
    }

    public function testEveryRulePortedIsSupported(): void
    {
        $configData = [
            'rules' => [
                [
                    'class' => LowercaseKeywordsFixer::class,
                    'config' => new stdClass(),
                ],
                [
                    'class' => ArraySyntaxFixer::class,
                    'config' => [
                        'syntax' => 'short',
                    ],
                ],
            ],
        ];

        $this->assertTrue($this->blinkSupportResolver->isFullySupported($configData));
    }

    public function testIgnoredOptionIsNotSupported(): void
    {
        putenv('ECS_BLINK_BIN=' . __DIR__ . '/Source/bin/ignored-options-stub');

        $configData = [
            'rules' => [
                [
                    'class' => ArraySyntaxFixer::class,
                    'config' => [
                        'syntax' => 'long',
                    ],
                ],
            ],
        ];
        $this->assertTrue($this->blinkSupportResolver->isFullySupported($configData));

        $configData['rules'][0]['config']['unknownOption'] = true;
        $this->assertFalse($this->blinkSupportResolver->isFullySupported($configData));
    }

    public function testSkippedCodeTheBinaryCannotSkipIsNotSupported(): void
    {
        putenv('ECS_BLINK_BIN=' . __DIR__ . '/Source/bin/ignored-options-stub');

        $configData = [
            'rules' => [
                [
                    'class' => ArraySyntaxFixer::class,
                    'config' => new stdClass(),
                ],
            ],
            'skips' => [
                [
                    'class' => ArraySyntaxFixer::class . '.SomeCode',
                ],
            ],
        ];

        $this->assertFalse($this->blinkSupportResolver->isFullySupported($configData));
    }

    public function testCustomCheckerIsNotSupported(): void
    {
        $configData = [
            'rules' => [
                [
                    'class' => LowercaseKeywordsFixer::class,
                    'config' => new stdClass(),
                ],
                [
                    'class' => 'App\Custom\MyCustomSniff',
                    'config' => new stdClass(),
                ],
            ],
        ];

        $this->assertFalse($this->blinkSupportResolver->isFullySupported($configData));
    }

    public function testRulesMissingInConfiguredBinary(): void
    {
        $configData = $this->createPortedConfigData();
        $configData['rules'][] = [
            'class' => 'App\Custom\MyCustomSniff',
            'config' => new stdClass(),
        ];

        // only a binary set in ecs.php is reported
        $this->assertSame([], $this->blinkSupportResolver->resolveRulesMissingInConfiguredBinary($configData));

        putenv('ECS_BLINK_BIN');
        SimpleParameterProvider::setParameter(Option::BLINK_BINARY, __DIR__ . '/Source/bin/list-checkers-stub');

        $this->assertSame(
            ['App\Custom\MyCustomSniff'],
            $this->blinkSupportResolver->resolveRulesMissingInConfiguredBinary($configData)
        );
    }

    public function testEmptyRulesAreNotSupported(): void
    {
        $this->assertFalse($this->blinkSupportResolver->isFullySupported([
            'rules' => [],
        ]));
    }

    public function testTabIndentationIsSupported(): void
    {
        SimpleParameterProvider::setParameter(Option::INDENTATION, Option::INDENTATION_TAB);

        $this->assertTrue($this->blinkSupportResolver->isFullySupported($this->createPortedConfigData()));
    }

    public function testWindowsLineEndingIsNotSupported(): void
    {
        SimpleParameterProvider::setParameter(Option::LINE_ENDING, "\r\n");

        $this->assertFalse($this->blinkSupportResolver->isFullySupported($this->createPortedConfigData()));
    }

    /**
     * @return array{rules: array<array{class: string, config: object}>}
     */
    private function createPortedConfigData(): array
    {
        return [
            'rules' => [
                [
                    'class' => LowercaseKeywordsFixer::class,
                    'config' => new stdClass(),
                ],
            ],
        ];
    }
}
