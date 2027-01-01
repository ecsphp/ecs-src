<?php

use PhpCsFixer\Fixer\ArrayNotation\ArraySyntaxFixer;
use PhpCsFixer\Fixer\Import\NoUnusedImportsFixer;
use PHP_CodeSniffer\Standards\Generic\Sniffs\Files\LineLengthSniff;
use Symfony\Component\DependencyInjection\Loader\Configurator\ContainerConfigurator;
use Symplify\EasyCodingStandard\ValueObject\Set\SetList;

return function (ContainerConfigurator $containerConfigurator) {
    $containerConfigurator->import(SetList::COMMON);
    $containerConfigurator->import(SetList::SPACES);
    $containerConfigurator->import(__DIR__ . '/custom-set.php');

    $services = $containerConfigurator->services();
    $services->defaults()
        ->autowire();
    $services->set(NoUnusedImportsFixer::class);
    $services->set(ArraySyntaxFixer::class)
        ->call('configure', [[
            'syntax' => 'short',
        ]]);
    $services->set(LineLengthSniff::class)
        ->property('lineLimit', 120)
        ->property('absoluteLineLimit', 150);

    $containerConfigurator->parameters()->set('paths', [__DIR__ . '/src']);
};
-----
<?php

use PhpCsFixer\Fixer\ArrayNotation\ArraySyntaxFixer;
use PhpCsFixer\Fixer\Import\NoUnusedImportsFixer;
use PHP_CodeSniffer\Standards\Generic\Sniffs\Files\LineLengthSniff;
use Symplify\EasyCodingStandard\Config\ECSConfig;
use Symplify\EasyCodingStandard\ValueObject\Set\SetList;

return ECSConfig::configure()
    ->withSets([
        SetList::COMMON,
        SetList::SPACES,
        __DIR__ . '/custom-set.php',
    ])
    ->withRules([
        NoUnusedImportsFixer::class,
    ])
    ->withConfiguredRule(ArraySyntaxFixer::class, [
            'syntax' => 'short',
        ])
    ->withConfiguredRule(LineLengthSniff::class, [
        'lineLimit' => 120,
        'absoluteLineLimit' => 150,
    ])
    ->withPaths([__DIR__ . '/src']);
