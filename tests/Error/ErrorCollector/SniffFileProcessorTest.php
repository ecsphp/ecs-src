<?php

declare(strict_types=1);

namespace Symplify\EasyCodingStandard\Tests\Error\ErrorCollector;

use Iterator;
use Nette\Utils\FileSystem;
use PHP_CodeSniffer\Standards\PSR12\Sniffs\Operators\OperatorSpacingSniff;
use PHPUnit\Framework\Attributes\DataProvider;
use Symplify\EasyCodingStandard\Caching\ChangedFilesDetector;
use Symplify\EasyCodingStandard\SniffRunner\Application\SniffFileProcessor;
use Symplify\EasyCodingStandard\SniffRunner\ValueObject\Error\CodingStandardError;
use Symplify\EasyCodingStandard\Testing\PHPUnit\AbstractTestCase;
use Symplify\EasyCodingStandard\ValueObject\Configuration;
use Symplify\EasyCodingStandard\ValueObject\Error\FileDiff;

final class SniffFileProcessorTest extends AbstractTestCase
{
    public function test(): void
    {
        $this->createContainerWithConfigs([__DIR__ . '/SniffRunnerSource/easy-coding-standard.php']);

        $sniffFileProcessor = $this->make(SniffFileProcessor::class);

        $changedFilesDetector = $this->make(ChangedFilesDetector::class);
        $changedFilesDetector->clearCache();

        $errorsAndFileDiffs = $sniffFileProcessor->processFile(
            __DIR__ . '/ErrorCollectorSource/NotPsr2Class.php.inc',
            new Configuration(),
        );

        /** @var FileDiff[] $fileDiffs */
        $fileDiffs = $errorsAndFileDiffs['file_diffs'] ?? [];
        $this->assertCount(1, $fileDiffs);

        // Make sure the strict typing declaration isn't affected when it shouldn't be.
        foreach ($fileDiffs[0]->getAppliedCheckers() as $appliedCheck) {
            $this->assertDoesNotMatchRegularExpression(
                sprintf('{%s(?:\..*)?}', preg_quote(OperatorSpacingSniff::class)),
                $appliedCheck
            );
        }

        /** @var CodingStandardError[] $codingStandardErrors */
        $codingStandardErrors = $errorsAndFileDiffs['coding_standard_errors'] ?? [];
        $this->assertCount(0, $codingStandardErrors);
    }

    /**
     * @see https://github.com/ecsphp/ecs/issues/365
     */
    public function testRepeatsAfterFixerConflict(): void
    {
        $this->assertFixedContents(
            'function-call-signature.php',
            'FixerConflict.php.inc',
            <<<'CODE_SAMPLE'
<?php

foo([
    (new Foo(
        'a',
        'b'
    ))->bar(),
]);

CODE_SAMPLE
        );
    }

    public function testKeepsContentsOfFirstConflictWhenSniffsNeverAgree(): void
    {
        $this->assertFixedContents(
            'opposite-brace-sniffs.php',
            'EndlessFixerConflict.php.inc',
            <<<'CODE_SAMPLE'
<?php

function some() {
    return true;
}

CODE_SAMPLE
        );
    }

    /**
     * @see https://github.com/ecsphp/ecs/issues/367
     */
    #[DataProvider('provideErrorLineData')]
    public function testErrorLineMatchesFileOnDisk(bool $isFixer, int $expectedLine): void
    {
        $this->createContainerWithConfigs([__DIR__ . '/SniffRunnerSource/method-name-and-inline-control.php']);

        $filePath = sys_get_temp_dir() . '/ecs_' . uniqid() . '.php';
        FileSystem::copy(__DIR__ . '/ErrorCollectorSource/ErrorBelowFixableCode.php.inc', $filePath);

        try {
            $errorsAndFileDiffs = $this->make(SniffFileProcessor::class)->processFile(
                $filePath,
                new Configuration(isFixer: $isFixer)
            );

            $codingStandardErrors = $errorsAndFileDiffs['coding_standard_errors'] ?? [];
            $this->assertCount(1, $codingStandardErrors);
            $this->assertSame($expectedLine, $codingStandardErrors[0]->getLine());

            $fileLines = explode("\n", FileSystem::read($filePath));
            $this->assertStringContainsString('bar_baz', $fileLines[$expectedLine - 1]);
        } finally {
            FileSystem::delete($filePath);
        }
    }

    /**
     * @return Iterator<string, array{bool, int}>
     */
    public static function provideErrorLineData(): Iterator
    {
        yield 'check keeps the original lines' => [false, 5];
        yield 'fix moves the lines' => [true, 6];
    }

    private function assertFixedContents(string $configFile, string $file, string $expectedContents): void
    {
        $this->createContainerWithConfigs([__DIR__ . '/SniffRunnerSource/' . $configFile]);

        $filePath = sys_get_temp_dir() . '/ecs_' . uniqid() . '.php';
        FileSystem::copy(__DIR__ . '/ErrorCollectorSource/' . $file, $filePath);

        try {
            $this->make(SniffFileProcessor::class)->processFile($filePath, new Configuration(isFixer: true));

            $this->assertSame($expectedContents, FileSystem::read($filePath));
        } finally {
            FileSystem::delete($filePath);
        }
    }
}
