package rules

import "testing"

func TestImportsWithCommentBetween(t *testing.T) {
	t.Parallel()
	comments := map[string]string{
		"line":     "// A comment.\n",
		"hash":     "# A comment.\n",
		"block":    "/* A comment. */\n",
		"docblock": "/**\n * A docblock.\n */\n",
	}
	noExtra := NoExtraBlankLines{}.WithConfig(map[string]any{"tokens": []any{"use"}}).(fixerRule)
	for name, comment := range comments {
		t.Run(name, func(t *testing.T) {
			t.Parallel()
			want := "<?php\n\nnamespace App;\n\nuse App\\Bar;\n" + comment + "use App\\Baz;\n\nfinal class Foo\n{\n}\n"

			got, _ := apply(t, noExtra, "<?php\n\nnamespace App;\n\nuse App\\Bar;\n\n"+comment+"use App\\Baz;\n\nfinal class Foo\n{\n}\n")
			if got != want {
				t.Fatalf("NoExtraBlankLines: got=%q", got)
			}

			got, changed := apply(t, SingleLineAfterImports{}, want)
			if changed || got != want {
				t.Fatalf("SingleLineAfterImports: changed=%v got=%q", changed, got)
			}
		})
	}
}
