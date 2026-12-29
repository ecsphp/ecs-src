package rules

import (
	"strconv"
	"sync"
	"testing"
)

// files are fixed in parallel, so the regex caches are written from many goroutines
func TestPhpUnitAttributesRegexCachesAreConcurrent(t *testing.T) {
	var wg sync.WaitGroup
	for range 16 {
		wg.Go(func() {
			for i := range 200 {
				name := "tag" + strconv.Itoa(i)
				if got := puaGetMatches(name, "@"+name+" foo\n")[1]; got != "foo" {
					t.Errorf("%s: got %q", name, got)
				}
				puaSingleStringRe(name)
			}
		})
	}
	wg.Wait()
}
