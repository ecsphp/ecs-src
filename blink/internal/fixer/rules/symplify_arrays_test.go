package rules

import (
	"slices"
	"testing"

	"github.com/ecsphp/ecs-src/blink/internal/fixer"
)

// expectations from each fixer run alone in PHP ECS

func TestArrayOpenerAndCloserNewlineSymplifyArrayParity(t *testing.T) {
	t.Parallel()
	cases := []struct{ src, want string }{
		{"<?php\n$a = ['a' => ['b' => 1], 'c' => 2];", "<?php\n$a = [\n'a' => [\n'b' => 1\n], 'c' => 2\n];"},
		{"<?php\nArr::divide([['one' => 1, 2 => 'second'], 1 => 'one']);", "<?php\nArr::divide([[\n'one' => 1, 2 => 'second'\n], 1 => 'one']);"},
		{"<?php\n$a = [1, [2 => 3]];", "<?php\n$a = [\n1, [\n2 => 3\n]];"},
		{"<?php\nfoo(['x' => [1, 2]]);", "<?php\nfoo([\n'x' => [1, 2]\n]);"},
		{"<?php\n$a = array('a' => array('b' => 1), 'c' => 2);", "<?php\n$a = array(\n'a' => array(\n'b' => 1\n), 'c' => 2\n);"},
	}
	for _, c := range cases {
		if got, _ := apply(t, ArrayOpenerAndCloserNewline{}, c.src); got != c.want {
			t.Errorf("src=%q got=%q want=%q", c.src, got, c.want)
		}
	}
}

func TestStandaloneLineInMultilineArraySymplifyArrayParity(t *testing.T) {
	t.Parallel()
	cases := []struct{ src, want string }{
		{"<?php\n$bus = new MessageBus([new HandleMessageMiddleware(new HandlersLocator(['a' => [1]]))]);", "<?php\n$bus = new MessageBus([new HandleMessageMiddleware(new HandlersLocator(['a' => [1]]))]);"},
		{"<?php\n$a = ['a' => 1, 'b' => ['c' => 2]];", "<?php\n$a = [\n    'a' => 1,\n    'b' => [\n        'c' => 2\n    ]\n];"},
		{"<?php\nfunction f() {\n    $x = foo(['k' => 1, 'j' => 2]);\n}", "<?php\nfunction f() {\n    $x = foo([\n        'k' => 1,\n        'j' => 2\n    ]);\n}"},
		{"<?php\n$a = [\n    'x' => ['y' => 1],\n];", "<?php\n$a = [\n    'x' => [\n        'y' => 1\n    ],\n];"},
		{"<?php\n$a = [1 => 'x', 2 => 'y'];\n$b = [1, 2];\n$c = ['k' => 1, 'j' => 2];", "<?php\n$a = [\n    1 => 'x',\n    2 => 'y'\n];\n$b = [1, 2];\n$c = ['k' => 1, 'j' => 2];"},
		{"<?php\n$a = ['x' => 1, // c\n'y' => 2];", "<?php\n$a = [\n    'x' => 1, // c\n'y' => 2\n];"},
	}
	for _, c := range cases {
		if got, _ := apply(t, StandaloneLineInMultilineArray{}, c.src); got != c.want {
			t.Errorf("src=%q got=%q want=%q", c.src, got, c.want)
		}
	}
}

func TestStandaloneLineSymfonyAttributeParamSymplifyArrayParity(t *testing.T) {
	t.Parallel()
	cases := []struct{ src, want string }{
		{"<?php\nclass A {\n    #[Route('/a', name: 'b')]\n    public function a() {}\n}", "<?php\nclass A {\n    #[Route(\n        '/a',\n        name: 'b'\n    )]\n    public function a() {}\n}"},
		{"<?php\nclass A {\n    #[Route('/a', /* b, c */ name: 'b')]\n    public function a() {}\n}", "<?php\nclass A {\n    #[Route(\n        '/a', /* b, c */ name: 'b'\n    )]\n    public function a() {}\n}"},
		{"<?php\n#[AsCommand(name: 'x')]\nclass A {}", "<?php\n#[AsCommand(\n    name: 'x'\n)]\nclass A {}"},
		{"<?php\nclass A {\n    #[Route(['a' => 1, 'b' => 2], name: 'b')]\n    public function a() {}\n}", "<?php\nclass A {\n    #[Route([\n        'a' => 1, 'b' => 2],\n        name: 'b'\n    )]\n    public function a() {}\n}"},
		{"<?php\nclass A {\n    #[Route('/a')]\n    public function a() {}\n}", "<?php\nclass A {\n    #[Route('/a')]\n    public function a() {}\n}"},
	}
	for _, c := range cases {
		if got, _ := apply(t, StandaloneLineSymfonyAttributeParam{}, c.src); got != c.want {
			t.Errorf("src=%q got=%q want=%q", c.src, got, c.want)
		}
	}
}

func TestNewWithParenthesesSymplifyArrayParity(t *testing.T) {
	t.Parallel()
	cases := []struct{ src, want string }{
		{"<?php\n$a = new #[A] class {};", "<?php\n$a = new #[A] class() {};"},
		{"<?php\n$a = new #[A(1)] class {};", "<?php\n$a = new #[A(1)] class {};"},
	}
	for _, c := range cases {
		if got, _ := apply(t, NewWithParentheses{}, c.src); got != c.want {
			t.Errorf("src=%q got=%q want=%q", c.src, got, c.want)
		}
	}
}

func TestMethodArgumentSpaceSymplifyArrayParity(t *testing.T) {
	t.Parallel()
	cases := []struct{ src, want string }{
		{"<?php\nfoo(// c\n$a, $b);", "<?php\nfoo(// c\n$a,\n    $b\n);"},
		{"<?php\n$x = (\n$a + $b);", "<?php\n$x = (\n    $a + $b\n);"},
		{"<?php\nlist(\n$a, $b) = $c;", "<?php\nlist(\n$a, $b) = $c;"},
		{"<?php\n$x = foo($a, bar(1,\n2), $b);", "<?php\n$x = foo($a, bar(\n    1,\n    2\n), $b);"},
		{"<?php\n$x = foo($a, [1,\n2], $b);", "<?php\n$x = foo($a, [1,\n2], $b);"},
		{"<?php\n$x = (int) (\n$a);", "<?php\n$x = (int) (\n    $a\n);"},
		{"<?php\n$x = $o->list(\n$a, $b);", "<?php\n$x = $o->list(\n    $a,\n    $b\n);"},
	}
	for _, c := range cases {
		if got, _ := apply(t, MethodArgumentSpace{}, c.src); got != c.want {
			t.Errorf("src=%q got=%q want=%q", c.src, got, c.want)
		}
	}
}

func TestSingleSpaceAroundConstructSymplifyArrayParity(t *testing.T) {
	t.Parallel()
	f := SingleSpaceAroundConstruct{}.WithConfig(map[string]any{"constructs_followed_by_a_single_space": []any{"comment"}}).(fixerRule)
	cases := []struct{ src, want string }{
		{"<?php echo 1; // c ?>x", "<?php echo 1; // c ?>x"},
		{"<?php echo 1; // c?>x", "<?php echo 1; // c ?>x"},
	}
	for _, c := range cases {
		if got, _ := apply(t, f, c.src); got != c.want {
			t.Errorf("src=%q got=%q want=%q", c.src, got, c.want)
		}
	}
}

func TestLongToShorthandOperatorSymplifyArrayParity(t *testing.T) {
	t.Parallel()
	cases := []struct{ src, want string }{
		{"<?php $a = $a + $b ? 1 : 2;", "<?php $a = $a + $b ? 1 : 2;"},
		{"<?php $a = $a . 'x' . 'y';", "<?php $a = $a . 'x' . 'y';"},
		{"<?php $a = $a + ($b * 2);", "<?php $a += ($b * 2);"},
		{"<?php $a = $a + $b instanceof C;", "<?php $a = $a + $b instanceof C;"},
		{"<?php foo($a = $a + 1);", "<?php foo($a += 1);"},
		{"<?php $a = $a + 1 ?>", "<?php $a += 1 ?>"},
	}
	for _, c := range cases {
		if got, _ := apply(t, LongToShorthandOperator{}, c.src); got != c.want {
			t.Errorf("src=%q got=%q want=%q", c.src, got, c.want)
		}
	}
}

// ECS runs fixers by priority and, within one, in the order it lists them
func TestPriorityOrderKeepsListedOrderWithinPriority(t *testing.T) {
	t.Parallel()
	fixers := []fixer.Fixer{StandaloneLineInMultilineArray{}, ArrayListItemNewline{}, StandaloneLinePlainConstructorParam{}, ArrayOpenerAndCloserNewline{}}
	PriorityOrder(fixers)
	var got []string
	for _, f := range fixers {
		got = append(got, f.Name())
	}
	want := []string{
		ArrayListItemNewline{}.Name(),
		StandaloneLinePlainConstructorParam{}.Name(),
		ArrayOpenerAndCloserNewline{}.Name(),
		StandaloneLineInMultilineArray{}.Name(),
	}
	if !slices.Equal(got, want) {
		t.Errorf("got %v want %v", got, want)
	}
}
