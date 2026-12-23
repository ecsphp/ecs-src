package rules

import "testing"

// TestRemoveCodeCoverageIgnore ports Symplify RemoveCodeCoverageIgnoreFixerTest:
// every Fixture/*.php.inc case, before -> after (or unchanged for skip_*).
func TestRemoveCodeCoverageIgnore(t *testing.T) {
	t.Parallel()
	cases := []struct {
		name string
		in   string
		want string
	}{
		{"adjacent_end_start", "<?php\n\nnamespace Symplify\\CodingStandard\\Tests\\Fixer\\Commenting\\RemoveCodeCoverageIgnoreFixer\\Fixture;\n\nfinal class AdjacentEndStart\n{\n    public function run(array $data): array\n    {\n        try {\n            // @codeCoverageIgnoreStart\n            $data[] = 'first';\n            // @codeCoverageIgnoreEnd\n            // @codeCoverageIgnoreStart\n            $data[] = 'second';\n\n            // @codeCoverageIgnoreStart\n        } catch (\\Throwable $throwable) {\n            $data[] = 'failed';\n        }\n        // @codeCoverageIgnoreEnd\n\n        return $data;\n    }\n}\n\n?>\n", "<?php\n\nnamespace Symplify\\CodingStandard\\Tests\\Fixer\\Commenting\\RemoveCodeCoverageIgnoreFixer\\Fixture;\n\nfinal class AdjacentEndStart\n{\n    public function run(array $data): array\n    {\n        try {\n            $data[] = 'first';\n            $data[] = 'second';\n        } catch (\\Throwable $throwable) {\n            $data[] = 'failed';\n        }\n\n        return $data;\n    }\n}\n\n?>\n"},
		{"doc_tags", "<?php\n\nnamespace Symplify\\CodingStandard\\Tests\\Fixer\\Commenting\\RemoveCodeCoverageIgnoreFixer\\Fixture;\n\n/**\n * @codeCoverageIgnore We know it works.\n */\nfinal class DocTags\n{\n    /**\n     * @codeCoverageIgnore\n     */\n    public function first(): void\n    {\n    }\n\n    /**\n     * Keeps the description.\n     *\n     * @codeCoverageIgnore Tested locally.\n     */\n    public function second(): void\n    {\n    }\n\n    /**\n     * @param int $value\n     * @codeCoverageIgnore\n     * @return int\n     */\n    public function third($value)\n    {\n        return $value;\n    }\n}\n\n?>\n", "<?php\n\nnamespace Symplify\\CodingStandard\\Tests\\Fixer\\Commenting\\RemoveCodeCoverageIgnoreFixer\\Fixture;\n\nfinal class DocTags\n{\n    public function first(): void\n    {\n    }\n\n    /**\n     * Keeps the description.\n     */\n    public function second(): void\n    {\n    }\n\n    /**\n     * @param int $value\n     * @return int\n     */\n    public function third($value)\n    {\n        return $value;\n    }\n}\n\n?>\n"},
		{"inline_comment", "<?php\n\nnamespace Symplify\\CodingStandard\\Tests\\Fixer\\Commenting\\RemoveCodeCoverageIgnoreFixer\\Fixture;\n\nfinal class InlineComment\n{\n    public function run(string $value): bool\n    {\n        return match ($value) {\n            'yes' => true,\n            default => false, // @codeCoverageIgnore\n        };\n    }\n}\n\n?>\n", "<?php\n\nnamespace Symplify\\CodingStandard\\Tests\\Fixer\\Commenting\\RemoveCodeCoverageIgnoreFixer\\Fixture;\n\nfinal class InlineComment\n{\n    public function run(string $value): bool\n    {\n        return match ($value) {\n            'yes' => true,\n            default => false,\n        };\n    }\n}\n\n?>\n"},
		{"skip_other_comments", "<?php\n\nnamespace Symplify\\CodingStandard\\Tests\\Fixer\\Commenting\\RemoveCodeCoverageIgnoreFixer\\Fixture;\n\nfinal class SkipOtherComments\n{\n    /**\n     * Coverage is checked with @codeCoverageIgnoreSomething elsewhere.\n     */\n    public function run(): void\n    {\n        // see codeCoverageIgnore in docs\n    }\n}\n", "<?php\n\nnamespace Symplify\\CodingStandard\\Tests\\Fixer\\Commenting\\RemoveCodeCoverageIgnoreFixer\\Fixture;\n\nfinal class SkipOtherComments\n{\n    /**\n     * Coverage is checked with @codeCoverageIgnoreSomething elsewhere.\n     */\n    public function run(): void\n    {\n        // see codeCoverageIgnore in docs\n    }\n}\n"},
		{"start_end_lines", "<?php\n\nnamespace Symplify\\CodingStandard\\Tests\\Fixer\\Commenting\\RemoveCodeCoverageIgnoreFixer\\Fixture;\n\nfinal class StartEndLines\n{\n    public function run(array $data): array\n    {\n        try {\n            $data[] = 'first';\n            // @codeCoverageIgnoreStart\n        } catch (\\Throwable $throwable) {\n            $data[] = 'failed';\n        }\n        // @codeCoverageIgnoreEnd\n\n        if ($data === []) {\n            // @codeCoverageIgnoreStart\n            $data[] = 'empty';\n            // @codeCoverageIgnoreEnd\n        }\n\n        return $data;\n    }\n}\n\n?>\n", "<?php\n\nnamespace Symplify\\CodingStandard\\Tests\\Fixer\\Commenting\\RemoveCodeCoverageIgnoreFixer\\Fixture;\n\nfinal class StartEndLines\n{\n    public function run(array $data): array\n    {\n        try {\n            $data[] = 'first';\n        } catch (\\Throwable $throwable) {\n            $data[] = 'failed';\n        }\n\n        if ($data === []) {\n            $data[] = 'empty';\n        }\n\n        return $data;\n    }\n}\n\n?>\n"},
	}
	for _, c := range cases {
		t.Run(c.name, func(t *testing.T) {
			t.Parallel()
			got, changed := apply(t, RemoveCodeCoverageIgnore{}, c.in)
			if got != c.want || changed != (c.in != c.want) {
				t.Fatalf("changed=%v\ngot:\n%s\nwant:\n%s", changed, got, c.want)
			}
			idempotent(t, RemoveCodeCoverageIgnore{}, got)
		})
	}
}

// TestRemoveCodeCoverageIgnoreTokenEdges covers how PHP-CS-Fixer tokenizes around
// the comment, outputs taken from the PHP fixer: "<?php" holds its line break,
// a comment's trailing whitespace belongs to the next token, and "}" of
// a group import, a property hook list or a dynamic brace is not a block brace.
func TestRemoveCodeCoverageIgnoreTokenEdges(t *testing.T) {
	t.Parallel()
	cases := []struct {
		name string
		in   string
		want string
	}{
		{"after_open", "<?php // @codeCoverageIgnoreStart\n$a = 1;\n", "<?php \n$a = 1;\n"},
		{"after_open_nl", "<?php\n// @codeCoverageIgnoreStart\n$a = 1;\n", "<?php\n\n$a = 1;\n"},
		{"close_tag", "<?php\n$a = 1;\n// @codeCoverageIgnore ?>\nhtml\n", "<?php\n$a = 1;\n ?>\nhtml\n"},
		{"trail_ws_line", "<?php\nfunction f() {\n    $a = 1;\n    // @codeCoverageIgnore   \n    $b = 1;\n}\n", "<?php\nfunction f() {\n    $a = 1;   \n    $b = 1;\n}\n"},
		{"trail_ws_brace", "<?php\nfunction f() {\n    $a = 1;\n\n    // @codeCoverageIgnore   \n}\n", "<?php\nfunction f() {\n    $a = 1;   \n}\n"},
		{"trail_ws_adjacent", "<?php\nfunction f() {\n    // @codeCoverageIgnoreStart\n    $a = 1;\n    // @codeCoverageIgnoreEnd   \n    // @codeCoverageIgnoreStart\n    $b = 1;\n}\n", "<?php\nfunction f() {\n    $a = 1;\n       \n    $b = 1;\n}\n"},
		{"trail_ws_prev_comment", "<?php\nfunction f() {\n    $a = 1;\n    // keep   \n    // @codeCoverageIgnore\n}\n", "<?php\nfunction f() {\n    $a = 1;\n    // keep\n}\n"},
		{"trail_ws_close", "<?php\n$a = 1;\n// @codeCoverageIgnore   ?>\nx\n", "<?php\n$a = 1;\n   ?>\nx\n"},
		{"open_crlf", "<?php\r\n\r\n// @codeCoverageIgnore\r\n$a = 1;\r\n", "<?php\r\n\r\r\n$a = 1;\r\n"},
		{"use_group", "<?php\nuse A\\{\n    B,\n\n    // @codeCoverageIgnore\n};\n", "<?php\nuse A\\{\n    B,\n\n};\n"},
		{"hook", "<?php\nclass A {\n    public string $x {\n        get => 1;\n\n        // @codeCoverageIgnore\n    }\n}\n", "<?php\nclass A {\n    public string $x {\n        get => 1;\n\n    }\n}\n"},
		{"hook_inner", "<?php\nclass A {\n    public string $x {\n        get {\n            return 1;\n\n            // @codeCoverageIgnore\n        }\n    }\n}\n", "<?php\nclass A {\n    public string $x {\n        get {\n            return 1;\n        }\n    }\n}\n"},
		{"dyn_prop", "<?php\n$a->{\n$b\n\n// @codeCoverageIgnore\n};\n", "<?php\n$a->{\n$b\n\n};\n"},
		{"class_const_fetch", "<?php\n$a = A::{\n$b\n\n// @codeCoverageIgnore\n};\n", "<?php\n$a = A::{\n$b\n\n};\n"},
		{"crlf", "<?php\r\nif ($a) {\r\n    $b = 1;\r\n\r\n    // @codeCoverageIgnoreEnd\r\n}\r\n$c = 1;\r\n    // @codeCoverageIgnore\r\n$d = 2;\r\n", "<?php\r\nif ($a) {\r\n    $b = 1;\r\n}\r\n$c = 1;\r\r\n$d = 2;\r\n"},
		{"single_doc", "<?php\n/** @codeCoverageIgnore */\nfunction f() {}\n", "<?php\n/** @codeCoverageIgnore */\nfunction f() {}\n"},
		{"doc_last_empty", "<?php\n/**\n * Foo\n *\n * @codeCoverageIgnoreStart\n */\nfunction f() {}\n", "<?php\n/**\n * Foo\n */\nfunction f() {}\n"},
	}
	for _, c := range cases {
		t.Run(c.name, func(t *testing.T) {
			t.Parallel()
			got, changed := apply(t, RemoveCodeCoverageIgnore{}, c.in)
			if got != c.want || changed != (c.in != c.want) {
				t.Fatalf("changed=%v\ngot:  %q\nwant: %q", changed, got, c.want)
			}
		})
	}
}
