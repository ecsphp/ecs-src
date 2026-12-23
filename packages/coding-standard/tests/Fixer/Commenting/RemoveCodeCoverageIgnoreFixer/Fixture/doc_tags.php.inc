<?php

namespace Symplify\CodingStandard\Tests\Fixer\Commenting\RemoveCodeCoverageIgnoreFixer\Fixture;

/**
 * @codeCoverageIgnore We know it works.
 */
final class DocTags
{
    /**
     * @codeCoverageIgnore
     */
    public function first(): void
    {
    }

    /**
     * Keeps the description.
     *
     * @codeCoverageIgnore Tested locally.
     */
    public function second(): void
    {
    }

    /**
     * @param int $value
     * @codeCoverageIgnore
     * @return int
     */
    public function third($value)
    {
        return $value;
    }
}

?>
-----
<?php

namespace Symplify\CodingStandard\Tests\Fixer\Commenting\RemoveCodeCoverageIgnoreFixer\Fixture;

final class DocTags
{
    public function first(): void
    {
    }

    /**
     * Keeps the description.
     */
    public function second(): void
    {
    }

    /**
     * @param int $value
     * @return int
     */
    public function third($value)
    {
        return $value;
    }
}

?>
