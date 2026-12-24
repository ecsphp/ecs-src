package rules

import "testing"

// expectations from Symplify's ArrayListItemNewlineFixer run alone in ECS
func TestArrayListItemNewline(t *testing.T) {
	t.Parallel()
	cases := []struct{ src, want string }{
		{"<?php\n$a = ['x' => 1, 'y' => 2];", "<?php\n$a = ['x' => 1,\n'y' => 2];"},
		{"<?php\n$a = ['x' => 1];", "<?php\n$a = ['x' => 1];"},
		{"<?php\n$a = [1, 2, 3];", "<?php\n$a = [1, 2, 3];"},
		{"<?php\n$a = [\n    'x' => 1,\n];", "<?php\n$a = [\n    'x' => 1,\n];"},
		{"<?php\n$a = (object) ['x' => 1, 'y' => 2];", "<?php\n$a = (object) ['x' => 1,\n'y' => 2];"},
		{"<?php\n$a = foo()['x'];", "<?php\n$a = foo()['x'];"},
		{"<?php\n$a = [\n    'x' => 1,\n    'y' => [\n        'z' => 2,\n    ], 'w' => 3,\n];", "<?php\n$a = [\n    'x' => 1,\n    'y' => [\n        'z' => 2,\n    ],\n'w' => 3,\n];"},
		{"<?php\nreturn [$a, $b, ['k' => 1, 'm' => 2]];", "<?php\nreturn [$a, $b, ['k' => 1,\n'm' => 2]];"},
		{"<?php\n$x = [\n    'a' => 1,\n\n    'b' => 2,\n];", "<?php\n$x = [\n    'a' => 1,\n\n    'b' => 2,\n];"},
		{"<?php\nyield 'x' => ['e', [\n    ['k' => 1, 'm' => 2],\n]];", "<?php\nyield 'x' => ['e', [\n    ['k' => 1,\n'm' => 2],\n]];"},
		{"<?php\n$r->setDefaults([\n    'special' => function ($options) {\n        [$first, $second] = $options->getPair();\n    },\n]);", "<?php\n$r->setDefaults([\n    'special' => function ($options) {\n        [$first, $second] = $options->getPair();\n    },\n]);"},
		{"<?php\nforeach ($handlers as ['threshold' => $threshold, 'handler' => $handler]) {\n}", "<?php\nforeach ($handlers as ['threshold' => $threshold, 'handler' => $handler]) {\n}"},
		{"<?php\n$a = ['x' => 1, /* c */ 'y' => 2, 'z' => [1, 2]];", "<?php\n$a = ['x' => 1, /* c */ 'y' => 2,\n'z' => [1, 2]];"},
		{"<?php\n[$a, ['k' => $b, 'm' => $c]] = $d;", "<?php\n[$a, ['k' => $b, 'm' => $c]] = $d;"},
	}
	for _, c := range cases {
		got, changed := apply(t, ArrayListItemNewline{}, c.src)
		if got != c.want || changed != (c.src != c.want) {
			t.Errorf("src=%q changed=%v got=%q want=%q", c.src, changed, got, c.want)
		}
	}
}
