<?php

declare(strict_types=1);

use PHP_CodeSniffer\Standards\Generic\Sniffs\Functions\OpeningFunctionBraceBsdAllmanSniff;
use PHP_CodeSniffer\Standards\Generic\Sniffs\Functions\OpeningFunctionBraceKernighanRitchieSniff;
use PHP_CodeSniffer\Standards\Generic\Sniffs\PHP\LowerCaseConstantSniff;
use Symplify\EasyCodingStandard\Config\ECSConfig;

return ECSConfig::configure()
    ->withRules([
        LowerCaseConstantSniff::class,
        OpeningFunctionBraceBsdAllmanSniff::class,
        OpeningFunctionBraceKernighanRitchieSniff::class,
    ]);
