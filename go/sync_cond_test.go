package main

import (
	"strings"
	"testing"
)

// sync.Cond is the GoCond helper: NewCond and a literal with L take the
// lock's handle, c.L is the Cond's locker handle, and Wait, Signal and
// Broadcast are called on the helper itself.
func TestSyncCondIsTheGoCondHelper(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "sync"

type Queue struct {
	mu   sync.Mutex
	cond *sync.Cond
	n    int
}

func (q *Queue) take() {
	q.cond.L.Lock()
	for q.n == 0 {
		q.cond.Wait()
	}
	q.n--
	q.cond.L.Unlock()
}

func main() {
	q := &Queue{}
	q.cond = sync.NewCond(&q.mu)
	var mu sync.Mutex
	c := sync.Cond{L: &mu}
	c.Broadcast()
	q.cond.Signal()
}
`)
	for _, want := range []string{
		"struct GoCond {",
		"impl GoCondLocker for GoMutex {",
		"GoCond::with_locker(mu.clone())",
		".cond.clone().l.lock();",
		".cond.wait()",
		".cond.clone().l.unlock();",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
	if strings.Contains(rust, "GoCondLocker for GoRWMutex") {
		t.Fatalf("GoRWMutex is not used, so it needs no Locker impl:\n%s", rust)
	}
}
