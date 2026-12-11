<?php

declare(strict_types=1);

namespace Symplify\EasyCodingStandard\Tests\Console\Command;

use PHPUnit\Framework\TestCase;

final class PathModeIntersectionTest extends TestCase
{
    public function testGlobalAndRuleSpecificSkips(): void
    {
        $directory = sys_get_temp_dir() . '/ecs-intersection-' . bin2hex(random_bytes(8));
        mkdir($directory . '/src/Excluded', 0777, true);
        mkdir($directory . '/outside', 0777, true);
        mkdir($directory . '/src/Feature/Legacy', 0777, true);
        $input = "<?php\n\$value = array(1);   \n";
        $allowed = $directory . '/src/Allowed.php';
        $excluded = $directory . '/src/Excluded/Skipped.php';
        $outside = $directory . '/outside/Outside.php';
        $excludedFile = $directory . '/src/Skipped.php';
        $excludedGlob = $directory . '/src/Feature/Legacy/Skipped.php';
        foreach ([$allowed, $excluded, $outside, $excludedFile, $excludedGlob] as $file) {
            file_put_contents($file, $input);
        }
        $config = <<<'CONFIG'
<?php
use Symplify\EasyCodingStandard\Config\ECSConfig;
use PhpCsFixer\Fixer\ArrayNotation\ArraySyntaxFixer;
use PhpCsFixer\Fixer\Whitespace\NoTrailingWhitespaceFixer;
return ECSConfig::configure()
    ->withoutParallel()
    ->withPaths([__DIR__ . '/src'])
    ->withRules([ArraySyntaxFixer::class, NoTrailingWhitespaceFixer::class])
    ->withSkip([__DIR__ . '/src/Excluded', __DIR__ . '/src/Skipped.php', __DIR__ . '/src/*/Legacy/*', ArraySyntaxFixer::class => [__DIR__ . '/src/Allowed.php']]);
CONFIG;
        file_put_contents($directory . '/ecs.php', $config);
        $command = escapeshellarg(PHP_BINARY) . ' ' . escapeshellarg(dirname(__DIR__, 3) . '/bin/ecs')
            . ' check --no-blink --fix --path-mode=intersection --config=' . escapeshellarg($directory . '/ecs.php')
            . ' ' . escapeshellarg($allowed) . ' ' . escapeshellarg($excluded) . ' ' . escapeshellarg($outside)
            . ' ' . escapeshellarg($excludedFile) . ' ' . escapeshellarg($excludedGlob) . ' 2>&1';
        exec($command, $output, $exitCode);

        self::assertSame(0, $exitCode, implode("\n", $output));
        self::assertSame("<?php\n\$value = array(1);\n", file_get_contents($allowed));
        self::assertSame($input, file_get_contents($excluded));
        self::assertSame($input, file_get_contents($outside));
        self::assertSame($input, file_get_contents($excludedFile));
        self::assertSame($input, file_get_contents($excludedGlob));
    }
}
