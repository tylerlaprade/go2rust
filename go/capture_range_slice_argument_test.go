package main

import (
	"strings"
	"testing"
)

// A goroutine that passes the loop's slice value to a function reads its own
// copy, xs_thread. The argument was written with the loop's name, which the
// moved closure does not have.
func TestGoroutineRangeSliceArgumentUsesTheCapture(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import (
	"fmt"
	"sync"
)

type Sink struct{ n int }

func (s *Sink) Add(xs []int) { s.n += len(xs) }

func main() {
	var wg sync.WaitGroup
	var mu sync.Mutex
	sink := &Sink{}
	for _, xs := range [][]int{{1, 2}, {3}} {
		wg.Add(1)
		go func() {
			defer wg.Done()
			mu.Lock()
			sink.Add(xs)
			mu.Unlock()
		}()
	}
	wg.Wait()
	fmt.Println(sink.n)
}
`)
	start := strings.Index(rust, "std::thread::spawn(")
	if start < 0 {
		t.Fatalf("expected a goroutine:\n%s", rust)
	}
	body := rust[start:]
	if strings.Contains(body, "Some(xs.clone())") || strings.Contains(body, "(*xs).clone()") {
		t.Fatalf("the goroutine should read its capture of xs:\n%s", body)
	}
}
