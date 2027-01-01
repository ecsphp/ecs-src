<?php

declare(strict_types=1);

use PhpCsFixer\Fixer\ArrayNotation\ArraySyntaxFixer;
use PhpCsFixer\Fixer\Import\NoUnusedImportsFixer;
use PhpCsFixer\Fixer\Strict\StrictParamFixer;
use PhpCsFixer\Fixer\Whitespace\NoTrailingWhitespaceFixer;
use Symplify\EasyCodingStandard\Config\ECSConfig;
use Symplify\EasyCodingStandard\ValueObject\Set\SetList;

return static function (ECSConfig $ecsConfig): void {
    $ecsConfig->paths([__DIR__ . '/src']);
    $ecsConfig->parallel(seconds: 240, jobSize: 10);
    $ecsConfig->cacheDirectory(__DIR__ . '/var/ecs');

    // single rules
    $ecsConfig->rule(NoUnusedImportsFixer::class);
    $ecsConfig->rules([
        NoUnusedImportsFixer::class,
        NoTrailingWhitespaceFixer::class, // cheap one
        StrictParamFixer::class,
        // later
    ]);
    $ecsConfig->rulesWithConfiguration([
        ArraySyntaxFixer::class => ['syntax' => 'short'],
    ]);

    $ecsConfig->sets([SetList::ARRAY, SetList::DOCBLOCK]);
};
-----
<?php

declare(strict_types=1);

use PhpCsFixer\Fixer\ArrayNotation\ArraySyntaxFixer;
use PhpCsFixer\Fixer\Import\NoUnusedImportsFixer;
use PhpCsFixer\Fixer\Strict\StrictParamFixer;
use PhpCsFixer\Fixer\Whitespace\NoTrailingWhitespaceFixer;
use Symplify\EasyCodingStandard\Config\ECSConfig;

return ECSConfig::configure()
    ->withPaths([__DIR__ . '/src'])
    ->withParallel(timeoutSeconds: 240, jobSize: 10)
    ->withCache(directory: __DIR__ . '/var/ecs')
    ->withRules([
        // single rules
        NoUnusedImportsFixer::class,
        // cheap one
        NoTrailingWhitespaceFixer::class,
        StrictParamFixer::class,
        // later
    ])
    ->withConfiguredRule(ArraySyntaxFixer::class, ['syntax' => 'short'])
    ->withPreparedSets(arrays: true, docblocks: true);
