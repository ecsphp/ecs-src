<?php

declare(strict_types=1);

namespace Symplify\EasyCodingStandard\Tests\Application\SingleFileProcessor;

use Override;
use RuntimeException;
use Symplify\EasyCodingStandard\Application\SingleFileProcessor;
use Symplify\EasyCodingStandard\Caching\ChangedFilesDetector;
use Symplify\EasyCodingStandard\Testing\PHPUnit\AbstractTestCase;
use Symplify\EasyCodingStandard\ValueObject\Configuration;

final class SingleFileProcessorTest extends AbstractTestCase
{
    private const string FAILING_FILE_PATH = __DIR__ . '/Fixture/with_class.php';

    private const string CLEAN_FILE_PATH = __DIR__ . '/Fixture/without_class.php';

    private SingleFileProcessor $singleFileProcessor;

    private ChangedFilesDetector $changedFilesDetector;

    #[Override]
    protected function setUp(): void
    {
        parent::setUp();

        $this->createContainerWithConfigs([__DIR__ . '/config/failing_sniff.php']);

        $this->singleFileProcessor = $this->make(SingleFileProcessor::class);
        $this->changedFilesDetector = $this->make(ChangedFilesDetector::class);

        $this->changedFilesDetector->invalidateFilePath(self::FAILING_FILE_PATH);
        $this->changedFilesDetector->invalidateFilePath(self::CLEAN_FILE_PATH);
    }

    public function testCleanFileIsCached(): void
    {
        $this->singleFileProcessor->processFilePath(self::CLEAN_FILE_PATH, new Configuration());

        $this->assertFalse($this->changedFilesDetector->hasFileChanged(self::CLEAN_FILE_PATH));
    }

    public function testFailedFileIsNotCached(): void
    {
        try {
            $this->singleFileProcessor->processFilePath(self::FAILING_FILE_PATH, new Configuration());
            $this->fail('The sniff should fail');
        } catch (RuntimeException $runtimeException) {
            $this->assertSame('Sniff failed', $runtimeException->getMessage());
        }

        $this->assertTrue($this->changedFilesDetector->hasFileChanged(self::FAILING_FILE_PATH));
    }
}
