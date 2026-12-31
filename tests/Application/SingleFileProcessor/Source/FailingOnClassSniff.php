<?php

declare(strict_types=1);

namespace Symplify\EasyCodingStandard\Tests\Application\SingleFileProcessor\Source;

use PHP_CodeSniffer\Files\File;
use PHP_CodeSniffer\Sniffs\Sniff;
use RuntimeException;

final class FailingOnClassSniff implements Sniff
{
    /**
     * @return int[]
     */
    public function register(): array
    {
        return [T_CLASS];
    }

    public function process(File $phpcsFile, int $stackPtr): never
    {
        throw new RuntimeException('Sniff failed');
    }
}
