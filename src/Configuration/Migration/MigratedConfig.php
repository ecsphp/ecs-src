<?php

declare(strict_types=1);

namespace Symplify\EasyCodingStandard\Configuration\Migration;

final readonly class MigratedConfig
{
    /**
     * @param string[] $removedSets
     */
    public function __construct(
        private string $contents,
        private array $removedSets
    ) {
    }

    public function getContents(): string
    {
        return $this->contents;
    }

    /**
     * @return string[]
     */
    public function getRemovedSets(): array
    {
        return $this->removedSets;
    }
}
