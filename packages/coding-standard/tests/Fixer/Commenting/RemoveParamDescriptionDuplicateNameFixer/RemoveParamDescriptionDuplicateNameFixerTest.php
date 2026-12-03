<?php

declare(strict_types=1);

namespace Symplify\CodingStandard\Tests\Fixer\Commenting\RemoveParamDescriptionDuplicateNameFixer;

use Iterator;
use PhpCsFixer\Tokenizer\Tokens;
use PHPUnit\Framework\Attributes\DataProvider;
use SplFileInfo;
use Symplify\CodingStandard\Fixer\Commenting\RemoveParamDescriptionDuplicateNameFixer;
use Symplify\CodingStandard\TokenRunner\Traverser\TokenReverser;
use Symplify\EasyCodingStandard\Testing\PHPUnit\AbstractCheckerTestCase;

final class RemoveParamDescriptionDuplicateNameFixerTest extends AbstractCheckerTestCase
{
    #[DataProvider('provideData')]
    public function test(string $filePath): void
    {
        $this->doTestFile($filePath);
    }

    public static function provideData(): Iterator
    {
        return self::yieldFiles(__DIR__ . '/Fixture');
    }

    #[DataProvider('provideLineEndings')]
    public function testLineEndings(string $lineEnding): void
    {
        $input = implode($lineEnding, [
            '<?php',
            '/**',
            ' * @param string $json JSON',
            ' */',
            'function duplicate(string $json): void {}',
            '',
            '/**',
            ' * @param string $payload Serialized request body',
            ' */',
            'function meaningful(string $payload): void {}',
            '',
        ]);
        $expected = str_replace('@param string $json JSON', '@param string $json', $input);
        $tokens = Tokens::fromCode($input);
        $fixer = new RemoveParamDescriptionDuplicateNameFixer(new TokenReverser());
        $fileInfo = new SplFileInfo(__FILE__);

        $fixer->fix($fileInfo, $tokens);
        self::assertSame($expected, $tokens->generateCode());

        $fixer->fix($fileInfo, $tokens);
        self::assertSame($expected, $tokens->generateCode());
    }

    public static function provideLineEndings(): Iterator
    {
        yield 'LF' => ["\n"];
        yield 'CRLF' => ["\r\n"];
        yield 'CR' => ["\r"];
    }

    public function provideConfig(): string
    {
        return __DIR__ . '/config/configured_rule.php';
    }
}
