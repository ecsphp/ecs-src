<?php

namespace Symplify\CodingStandard\Tests\Fixer\Commenting\RemoveCodeCoverageIgnoreFixer\Fixture;

final class StartEndLines
{
    public function run(array $data): array
    {
        try {
            $data[] = 'first';
            // @codeCoverageIgnoreStart
        } catch (\Throwable $throwable) {
            $data[] = 'failed';
        }
        // @codeCoverageIgnoreEnd

        if ($data === []) {
            // @codeCoverageIgnoreStart
            $data[] = 'empty';
            // @codeCoverageIgnoreEnd
        }

        return $data;
    }
}

?>
-----
<?php

namespace Symplify\CodingStandard\Tests\Fixer\Commenting\RemoveCodeCoverageIgnoreFixer\Fixture;

final class StartEndLines
{
    public function run(array $data): array
    {
        try {
            $data[] = 'first';
        } catch (\Throwable $throwable) {
            $data[] = 'failed';
        }

        if ($data === []) {
            $data[] = 'empty';
        }

        return $data;
    }
}

?>
