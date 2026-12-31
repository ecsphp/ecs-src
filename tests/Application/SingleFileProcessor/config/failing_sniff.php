<?php

declare(strict_types=1);

use Symplify\EasyCodingStandard\Config\ECSConfig;
use Symplify\EasyCodingStandard\Tests\Application\SingleFileProcessor\Source\FailingOnClassSniff;

return ECSConfig::configure()
    ->withRules([FailingOnClassSniff::class]);
