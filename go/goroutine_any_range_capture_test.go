package main

import (
	"strings"
	"testing"
)

// A goroutine that uses the range variable of a []any captured it with
// .clone(), and Box<dyn Any> has no Clone.
func TestGoroutineCopiesABareAnyRangeValue(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import (
	"fmt"
	"sync"
)

func main() {
	vals := []any{1, "two"}
	var wg sync.WaitGroup
	for _, v := range vals {
		wg.Add(1)
		go func() {
			defer wg.Done()
			fmt.Println(v)
		}()
	}
	wg.Wait()
}
`)
	if strings.Contains(rust, "let v_thread = v.clone();") {
		t.Fatalf("the goroutine should not clone the box:\n%s", rust)
	}
	if !strings.Contains(rust, "let v_thread = go_any_clone(v.as_ref());") {
		t.Fatalf("expected the goroutine to copy the boxed value:\n%s", rust)
	}
}
