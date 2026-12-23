<?php

namespace Symplify\CodingStandard\Tests\Fixer\Commenting\RemoveCodeCoverageIgnoreFixer\Fixture;

final class AdjacentEndStart
{
    public function run(array $data): array
    {
        try {
            // @codeCoverageIgnoreStart
            $data[] = 'first';
            // @codeCoverageIgnoreEnd
            // @codeCoverageIgnoreStart
            $data[] = 'second';

            // @codeCoverageIgnoreStart
        } catch (\Throwable $throwable) {
            $data[] = 'failed';
        }
        // @codeCoverageIgnoreEnd

        return $data;
    }
}

?>
-----
<?php

namespace Symplify\CodingStandard\Tests\Fixer\Commenting\RemoveCodeCoverageIgnoreFixer\Fixture;

final class AdjacentEndStart
{
    public function run(array $data): array
    {
        try {
            $data[] = 'first';
            $data[] = 'second';
        } catch (\Throwable $throwable) {
            $data[] = 'failed';
        }

        return $data;
    }
}

?>
