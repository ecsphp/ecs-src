<?php

namespace Symplify\CodingStandard\Tests\Fixer\Commenting\RemoveCodeCoverageIgnoreFixer\Fixture;

final class SkipOtherComments
{
    /**
     * Coverage is checked with @codeCoverageIgnoreSomething elsewhere.
     */
    public function run(): void
    {
        // see codeCoverageIgnore in docs
    }
}
