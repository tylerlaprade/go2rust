package main

import (
	"strings"
	"testing"
)

// A variable holding a pointer to a slice element, captured by a goroutine,
// is an Option of the element pointer: sync/atomic works on the element
// pointer it holds (#516, atomic_captured_element_pointers_goroutines).
func TestAtomicTargetOfACapturedElementPointerIsTheElementPointer(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import (
	"fmt"
	"sync"
	"sync/atomic"
)

func main() {
	counts := []int64{0}
	c := &counts[0]
	var wg sync.WaitGroup
	wg.Add(1)
	go func() {
		defer wg.Done()
		atomic.AddInt64(c, 1)
	}()
	wg.Wait()
	fmt.Println(atomic.LoadInt64(c))
}
`)
	if !strings.Contains(rust, "let __target = c_thread.as_ref().unwrap().clone();") {
		t.Fatalf("the target is the element pointer c holds:\n%s", rust)
	}
}
