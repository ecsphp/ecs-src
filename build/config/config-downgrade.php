<?php

declare(strict_types=1);

use Rector\Config\RectorConfig;
use Rector\DowngradePhp80\Rector\Enum_\DowngradeEnumToConstantListClassRector;

return RectorConfig::configure()
    ->withDowngradeSets(php80: true)
    // can be removed once Rector with https://github.com/rectorphp/rector-downgrade-php/pull/444 is released
    ->withRules([DowngradeEnumToConstantListClassRector::class])
    ->withSkip([
        '*/Tests/*',
        '*/tests/*',
        '*/Fixtures/DirectoryExpansion/.hiddenAbove/*'
    ]);
