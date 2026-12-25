package rules

import (
	"os"
	"strconv"
	"strings"
	"testing"
)

// ecs-fixer-priorities.txt holds PHP's getPriority() per fixer class, written
// by bin/fixer-priorities.php.
func TestPrioritiesMatchPHP(t *testing.T) {
	t.Parallel()
	data, err := os.ReadFile("../../../ecs-fixer-priorities.txt")
	if err != nil {
		t.Fatal(err)
	}
	got := map[string]int{}
	for _, f := range All() {
		got[f.Name()] = priorityByName(f)
	}
	for line := range strings.Lines(string(data)) {
		class, value, _ := strings.Cut(strings.TrimSpace(line), " ")
		want, err := strconv.Atoi(value)
		if err != nil {
			t.Fatalf("bad line %q", line)
		}
		if have, ok := got[class]; ok && have != want {
			t.Errorf("%s: priority %d, PHP has %d", class, have, want)
		}
	}
}
