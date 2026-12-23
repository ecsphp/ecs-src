<?php

namespace Symplify\CodingStandard\Tests\Fixer\Commenting\RemoveCodeCoverageIgnoreFixer\Fixture;

final class InlineComment
{
    public function run(string $value): bool
    {
        return match ($value) {
            'yes' => true,
            default => false, // @codeCoverageIgnore
        };
    }
}

?>
-----
<?php

namespace Symplify\CodingStandard\Tests\Fixer\Commenting\RemoveCodeCoverageIgnoreFixer\Fixture;

final class InlineComment
{
    public function run(string $value): bool
    {
        return match ($value) {
            'yes' => true,
            default => false,
        };
    }
}

?>
