<?php

declare(strict_types=1);

namespace Symplify\EasyCodingStandard\Tests\SniffRunner\File;

use PHPUnit\Framework\TestCase;
use Symfony\Component\Process\Process;

final class SniffConfigFactoryTest extends TestCase
{
    public function testStdinIsNotRead(): void
    {
        $projectDirectory = dirname(__DIR__, 3);

        $code = <<<'PHP'
require $argv[1] . '/vendor/autoload.php';
require_once $argv[1] . '/vendor/squizlabs/php_codesniffer/autoload.php';
Symplify\EasyCodingStandard\SniffRunner\File\SniffConfigFactory::create();
echo stream_get_contents(STDIN);
PHP;

        $process = new Process([PHP_BINARY, '-r', $code, '--', $projectDirectory]);
        $process->setInput('some content');
        $process->mustRun();

        $this->assertSame('some content', $process->getOutput());
    }
}
