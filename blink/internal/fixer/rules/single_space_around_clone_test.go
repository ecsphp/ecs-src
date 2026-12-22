package rules

import "testing"

func TestSingleSpaceAroundConstructKeepsCloneCall(t *testing.T) {
	t.Parallel()
	f, ok := ByName(`PhpCsFixer\Fixer\LanguageConstruct\SingleSpaceAroundConstructFixer`)
	if !ok {
		t.Fatal("SingleSpaceAroundConstructFixer is not registered")
	}
	cases := []struct{ src, want string }{
		{"$a = clone($b, ['c' => 1]);", "$a = clone($b, ['c' => 1]);"},
		{"$a = clone($b);", "$a = clone($b);"},
		{"$a = CLONE($b);", "$a = CLONE($b);"},
		{`$a = \clone($b);`, `$a = \clone($b);`},
		{`$a = \clone  ($b);`, `$a = \clone  ($b);`},
		{"$a = clone  ($b);", "$a = clone ($b);"},
		{"$a = clone  $b;", "$a = clone $b;"},
		{"$a = clone/* c */$b;", "$a = clone /* c */ $b;"},
	}
	for _, c := range cases {
		got, changed := apply(t, f, "<?php\n"+c.src+"\n")
		if want := "<?php\n" + c.want + "\n"; got != want || changed != (c.src != c.want) {
			t.Errorf("%s\n got=%q changed=%v\nwant=%q", c.src, got, changed, want)
		}
	}
}
