<?php

declare(strict_types=1);

namespace Symplify\EasyCodingStandard\Blink;

use Symplify\EasyCodingStandard\Blink\Exception\EcsRustBinaryNotFoundException;
use Symplify\EasyCodingStandard\DependencyInjection\SimpleParameterProvider;
use Symplify\EasyCodingStandard\Exception\ShouldNotHappenException;
use Symplify\EasyCodingStandard\FixerRunner\WhitespacesFixerConfigFactory;
use Symplify\EasyCodingStandard\ValueObject\Option;

/**
 * Decides whether blink can fully handle a resolved ECS config: every configured
 * rule must map to a blink fixer. A custom sniff/fixer, any not-yet-ported rule,
 * options of a rule that takes none in blink or a non-default line ending (blink only knows "\n") makes it unsupported, so
 * the caller falls back to the PHP engine.
 *
 * @see \Symplify\EasyCodingStandard\Tests\Blink\BlinkSupportResolverTest
 */
final readonly class BlinkSupportResolver
{
    public function __construct(
        private EcsRustBinaryLocator $ecsRustBinaryLocator,
        private WhitespacesFixerConfigFactory $whitespacesFixerConfigFactory,
    ) {
    }

    /**
     * @param array{rules: array<array{class: string, config: object|array<string, mixed>}>} $configData
     */
    public function isFullySupported(array $configData): bool
    {
        $ruleClasses = array_column($configData['rules'], 'class');
        if ($ruleClasses === []) {
            return false;
        }

        if (! $this->hasDefaultLineEnding()) {
            return false;
        }

        $supportedCheckerClasses = $this->resolveSupportedCheckerClasses();
        if ($supportedCheckerClasses === []) {
            return false;
        }

        if (array_diff($ruleClasses, $supportedCheckerClasses) !== []) {
            return false;
        }

        return $this->resolveRulesWithIgnoredOptions($configData) === [];
    }

    /**
     * Rules the binary set in ecs.php does not know, or whose options it ignores, e.g. as it was built before they were added
     *
     * @param array{rules: array<array{class: string, config: object|array<string, mixed>}>} $configData
     * @return string[]
     */
    public function resolveRulesMissingInConfiguredBinary(array $configData): array
    {
        if (! SimpleParameterProvider::hasParameter(Option::BLINK_BINARY)) {
            return [];
        }

        $ruleClasses = array_column($configData['rules'], 'class');

        $missingRules = array_diff($ruleClasses, $this->resolveSupportedCheckerClasses());

        return array_values(array_unique([...$missingRules, ...$this->resolveRulesWithIgnoredOptions($configData)]));
    }

    /**
     * Blink runs these with their defaults, whatever ecs.php sets
     *
     * @param array{rules: array<array{class: string, config: object|array<string, mixed>}>} $configData
     * @return string[]
     */
    private function resolveRulesWithIgnoredOptions(array $configData): array
    {
        $configuredRules = array_filter(
            $configData['rules'],
            static fn (array $rule): bool => (array) $rule['config'] !== []
        );

        if ($configuredRules === []) {
            return [];
        }

        return array_values(array_diff(
            array_column($configuredRules, 'class'),
            $this->resolveSupportedCheckerClasses('--configurable')
        ));
    }

    private function hasDefaultLineEnding(): bool
    {
        return $this->whitespacesFixerConfigFactory->create()
            ->getLineEnding() === "\n";
    }

    /**
     * @return string[]
     */
    private function resolveSupportedCheckerClasses(string $option = ''): array
    {
        try {
            $binary = $this->ecsRustBinaryLocator->locate();
        } catch (EcsRustBinaryNotFoundException $ecsRustBinaryNotFoundException) {
            // a binary set in ecs.php must not fall back to the PHP engine without a word
            if (SimpleParameterProvider::hasParameter(Option::BLINK_BINARY)) {
                throw $ecsRustBinaryNotFoundException;
            }

            return [];
        }

        $command = rtrim(escapeshellarg($binary) . ' list-checkers ' . $option);

        exec($command, $outputLines, $exitCode);
        if ($exitCode !== 0) {
            if (SimpleParameterProvider::hasParameter(Option::BLINK_BINARY)) {
                throw new ShouldNotHappenException(sprintf(
                    'The blink binary "%s" failed to list its rules, exit code %d. Check that it is executable and built for this platform, or run with "--no-blink" to use the PHP engine.',
                    $binary,
                    $exitCode,
                ));
            }

            return [];
        }

        return $this->parseCheckerClasses($outputLines);
    }

    /**
     * Lines of "list-checkers" look like "  - PhpCsFixer\Fixer\...\FooFixer", with an option there is only the class.
     * A binary built before "--configurable" was added lists all its rules for it.
     *
     * @param string[] $outputLines
     * @return string[]
     */
    private function parseCheckerClasses(array $outputLines): array
    {
        $checkerClasses = [];

        foreach ($outputLines as $outputLine) {
            if (preg_match('#^\s*(?:-\s*)?(?<class>\S+)$#', $outputLine, $matches) !== 1) {
                continue;
            }

            $checkerClasses[] = $matches['class'];
        }

        return $checkerClasses;
    }
}
