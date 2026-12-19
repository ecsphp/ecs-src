package rules

import "testing"

func TestMethodArgumentSpaceSensitiveParameter(t *testing.T) {
	t.Parallel()
	standalone := map[string]any{"attribute_placement": "standalone"}
	cases := []struct {
		name   string
		config map[string]any
		in     string
		want   string
	}{
		{"inline is kept", nil, "<?php function foo(\n    string $a,\n    #[\\SensitiveParameter] string $b,\n) {}", "<?php function foo(\n    string $a,\n    #[\\SensitiveParameter] string $b,\n) {}"},
		{"imported name is kept", nil, "<?php function foo(\n    #[SensitiveParameter] string $a,\n) {}", "<?php function foo(\n    #[SensitiveParameter] string $a,\n) {}"},
		{"own line is kept", nil, "<?php function foo(\n    #[\\SensitiveParameter]\n    string $a,\n) {}", "<?php function foo(\n    #[\\SensitiveParameter]\n    string $a,\n) {}"},
		{"arguments are still split", nil, "<?php function foo(string $a,\n    #[\\SensitiveParameter] string $b) {}", "<?php function foo(\n    string $a,\n    #[\\SensitiveParameter] string $b\n) {}"},
		{"other attribute is still split", nil, "<?php function foo(\n    #[Foo] #[\\SensitiveParameter] string $a,\n) {}", "<?php function foo(\n    #[Foo]\n    #[\\SensitiveParameter] string $a,\n) {}"},
		{"explicit standalone splits it", standalone, "<?php function foo(\n    #[\\SensitiveParameter] string $a,\n) {}", "<?php function foo(\n    #[\\SensitiveParameter]\n    string $a,\n) {}"},
	}
	for _, c := range cases {
		t.Run(c.name, func(t *testing.T) {
			t.Parallel()
			rule := MethodArgumentSpace{}.WithConfig(c.config).(fixerRule)
			if got, _ := apply(t, rule, c.in); got != c.want {
				t.Fatalf("got=%q want=%q", got, c.want)
			}
		})
	}
}
