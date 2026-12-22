package rules

import "testing"

func TestSlevomatRequireNullSafeObjectOperatorKeepsDifferentComparisons(t *testing.T) {
	t.Parallel()
	cases := []struct{ src, want string }{
		{"$x = $a !== null && $a->b() === null;", "$x = $a !== null && $a->b() === null;"},
		{"$x = $a === null || $a->b() !== null;", "$x = $a === null || $a->b() !== null;"},
		{"$x = null !== $a && $a->b === null;", "$x = null !== $a && $a->b === null;"},
		{"$x = $a !== null && $a->b() === null ? 1 : 2;", "$x = $a !== null && $a->b() === null ? 1 : 2;"},
		{"$x = $a !== null && $a->b() !== null;", "$x = $a?->b() !== null;"},
		{"$x = $a === null || $a->b() === null;", "$x = $a?->b() === null;"},
	}
	for _, c := range cases {
		got, changed := apply(t, SlevomatRequireNullSafeObjectOperator{}, "<?php\n"+c.src+"\n")
		if want := "<?php\n" + c.want + "\n"; got != want || changed != (c.src != c.want) {
			t.Errorf("%s\n got=%q changed=%v\nwant=%q", c.src, got, changed, want)
		}
	}
}
