<?php

declare(strict_types=1);

namespace Symplify\EasyCodingStandard\Tests\Console\Command;

use PHPUnit\Framework\TestCase;
use Symfony\Component\Process\Process;

final class WorkerCommandTest extends TestCase
{
    public function testWorkerStopsWhenMainProcessIsGoneBeforeAcceptingItsConnection(): void
    {
        if (PHP_OS_FAMILY === 'Windows') {
            $this->markTestSkipped('Process pipes are not supported on Windows');
        }

        // the worker can connect, but nobody accepts the connection
        $server = stream_socket_server('tcp://127.0.0.1:0');
        $this->assertIsResource($server);
        $port = parse_url('tcp://' . stream_socket_get_name($server, false), PHP_URL_PORT);

        $projectDirectory = dirname(__DIR__, 3);

        // without any input, the STDIN pipe of the worker is closed right away
        $process = new Process([
            PHP_BINARY,
            $projectDirectory . '/bin/ecs',
            'worker',
            '--config',
            $projectDirectory . '/ecs.php',
            '--port',
            (string) $port,
            '--identifier',
            'some_identifier',
        ]);
        $process->setTimeout(20);
        $process->run();

        fclose($server);

        $this->assertSame(0, $process->getExitCode(), $process->getOutput() . $process->getErrorOutput());
    }
}
