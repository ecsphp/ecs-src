package rules

import "testing"

// The expected code comes from PHP ECS.
func TestParityWithPhpEcs(t *testing.T) {
	t.Parallel()
	cases := []struct {
		name      string
		rule      fixerRule
		src, want string
	}{
		{
			"a comma with a comment after it keeps its line, the blank line after \"[\" goes",
			StandaloneLineInMultilineArray{},
			"<?php\n\nreturn [\n\n    /* c */\n    'a' => 1, /* d */ 'b' => 2,\n\n];\n",
			"<?php\n\nreturn [\n    /* c */\n    'a' => 1, /* d */ 'b' => 2,\n];\n",
		},
		{
			"\"new class\" with a \"{\" in its arguments, and a member with a comment after it",
			ClassAttributesSeparation{}.WithConfig(map[string]any{"elements": map[string]any{"const": "one", "property": "one", "method": "one"}}),
			"<?php\n\n$x = new class([new class() {\n    public $a;\n}]) extends B {\n    public $b;\n};\n\nclass C\n{\n    const A = 1; // a\n    const B = 2;\n}\n",
			"<?php\n\n$x = new class([new class() {\n    public $a;\n}]) extends B {\n\n    public $b;\n};\n\nclass C\n{\n    const A = 1; // a\n\n    const B = 2;\n}\n",
		},
		{
			"static properties",
			StandardizeIncrement{},
			"<?php\n\nstatic::$a += 1;\nFoo::$b -= 1;\n$c = parent::$d += 1;\n",
			"<?php\n\n++static::$a;\n--Foo::$b;\n$c = ++parent::$d;\n",
		},
		{
			"a re-indented line loses the blank lines above it",
			MethodChainingIndentation{},
			"<?php\n\n$node\n    ->a()\n        ->b()\n\n        ->c()\n\n        // d\n        ->e();\n",
			"<?php\n\n$node\n    ->a()\n    ->b()\n    ->c()\n\n        // d\n    ->e();\n",
		},
		{
			"\"class\" of \"$a->b::class\" is no property name",
			YodaStyle{},
			"<?php\n\nif ($a->b::class === $c) {}\nif ($a->b::C === $c) {}\n",
			"<?php\n\nif ($c === $a->b::class) {}\nif ($a->b::C === $c) {}\n",
		},
		{
			"the space between a line comment and \"?>\"",
			NoTrailingWhitespaceInComment{},
			"<p><?php if ($a) { // b ?></p><?php } ?>\n",
			"<p><?php if ($a) { // b?></p><?php } ?>\n",
		},
		{
			"grouping parentheses",
			MethodArgumentSpace{},
			"<?php\n\n$a = $b.(1 === $c\n    ? 2 : 3\n);\nif ($d && ($e\n    || $f)\n) {}\n",
			"<?php\n\n$a = $b.(\n    1 === $c\n    ? 2 : 3\n);\nif ($d && ($e\n    || $f)\n) {}\n",
		},
		{
			"interfaces are not fixed",
			ClassReferenceNameCasing{},
			"<?php\n\n$a = \\DateTimeinterface::ATOM;\n$b = new \\datetime();\n",
			"<?php\n\n$a = \\DateTimeinterface::ATOM;\n$b = new \\DateTime();\n",
		},
		{
			"no comma after a heredoc",
			ArrayListItemNewline{},
			"<?php\n\n$a = ['b' => <<<X\n    c\n    X];\n",
			"<?php\n\n$a = ['b' => <<<X\n    c\n    X];\n",
		},
		{
			"the heredoc end has no line feed",
			ArrayOpenerAndCloserNewline{},
			"<?php\n\n$a = ['b' => <<<X\n    c\n    X];\n",
			"<?php\n\n$a = [\n'b' => <<<X\n    c\n    X\n];\n",
		},
		{
			"the parentheses of a string pair",
			ArrayListItemNewline{},
			"<?php\n\n$a = [\n    'accessor' => static function (string $accessor) use ($propertyMetadata, $className, $name): string {\n        $accessor = \"$functionName($arguments)\";\n    },\n];\n",
			"<?php\n\n$a = [\n    'accessor' => static function (string $accessor) use ($propertyMetadata, $className, $name): string {\n        $accessor = \"$functionName($arguments)\";\n    },\n];\n",
		},
		{
			"the braces around code in a string pair",
			ArrayListItemNewline{},
			"<?php\n\n$a = [\n    [\n        'id' => \"0-{$segmentA->getId()}\", 'name' => $segmentA->getName(), 'link' => \"/s/segments/view/{$segmentA->getId()}\",\n    ],\n];\n",
			"<?php\n\n$a = [\n    [\n        'id' => \"0-{$segmentA->getId()}\",\n'name' => $segmentA->getName(),\n'link' => \"/s/segments/view/{$segmentA->getId()}\",\n    ],\n];\n",
		},
	}
	for _, c := range cases {
		if got, _ := apply(t, c.rule, c.src); got != c.want {
			t.Errorf("%s:\n got: %q\nwant: %q", c.name, got, c.want)
		}
	}
}
