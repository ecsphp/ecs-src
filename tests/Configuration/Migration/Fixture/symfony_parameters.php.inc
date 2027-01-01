<?php

declare(strict_types=1);

use Symfony\Component\DependencyInjection\Loader\Configurator\ContainerConfigurator;
use Symplify\EasyCodingStandard\Configuration\Option;
use Symplify\EasyCodingStandard\ValueObject\Set\SetList;
use Symplify\CodingStandard\Fixer\LineLength\LineLengthFixer;

return static function (ContainerConfigurator $containerConfigurator): void {
    $parameters = $containerConfigurator->parameters();
    $parameters->set(Option::SETS, [
        SetList::CLEAN_CODE,
        SetList::PSR_12,
        SetList::SYMFONY,
    ]);

    // our code
    $parameters->set(Option::PATHS, [
        __DIR__ . '/src',
    ]);

    $parameters->set(Option::INDENTATION, Option::INDENTATION_TAB);
    $parameters->set('line_ending', "\n");
    $parameters->set(Option::PARALLEL, true);

    $parameters->set(Option::SKIP, [
        LineLengthFixer::class => null
    ]);
};
-----
<?php

declare(strict_types=1);

use Symplify\EasyCodingStandard\Config\ECSConfig;
use Symplify\EasyCodingStandard\ValueObject\Option;
use Symplify\CodingStandard\Fixer\LineLength\LineLengthFixer;

return ECSConfig::configure()
    ->withPreparedSets(cleanCode: true, psr12: true)
    // our code
    ->withPaths([
        __DIR__ . '/src',
    ])
    ->withSpacing(indentation: Option::INDENTATION_TAB, lineEnding: "\n")
    ->withParallel()
    ->withSkip([
        LineLengthFixer::class => null
    ]);
