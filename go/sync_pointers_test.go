package main

import (
	"strings"
	"testing"
)

// A *sync.WaitGroup is the WaitGroup itself, as a *sync.Mutex is the
// GoMutex: new makes one, a function returns one, and a nil one is the
// WaitGroup's own nil, compared with go_is_nil and go_ptr_eq.
func TestSyncPointersAreTheirHelpers(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "sync"

type Job struct {
	wg *sync.WaitGroup
}

func newGroup() *sync.WaitGroup {
	return new(sync.WaitGroup)
}

func main() {
	var j Job
	wg := newGroup()
	wg.Add(1)
	isNil := j.wg == nil
	j.wg = wg
	same := j.wg == wg
	j.wg.Done()
	wg.Wait()
	_, _ = isNil, same
}
`)
	for _, want := range []string{
		"fn new_group() -> WaitGroup {",
		"WaitGroup::new()",
		"= WaitGroup::nil();",
		"wg.add(1);",
		"__mutex.go_is_nil() }",
		"WaitGroup::go_ptr_eq(&__left, &__right) }",
		"fn go_is_nil(&self) -> bool {",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
	if strings.Contains(rust, "Option<WaitGroup>") {
		t.Fatalf("a *sync.WaitGroup should not be a cell:\n%s", rust)
	}
}

// The nil of a WaitGroup is written only for a program that has a nil
// one: a *sync.WaitGroup parameter alone needs none.
func TestSyncPointerNilOnlyWhenNeeded(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "sync"

func work(wg *sync.WaitGroup) {
	defer wg.Done()
}

func main() {
	var wg sync.WaitGroup
	wg.Add(1)
	go work(&wg)
	wg.Wait()
}
`)
	if !strings.Contains(rust, "struct WaitGroup {") {
		t.Fatalf("missing the WaitGroup helper:\n%s", rust)
	}
	if strings.Contains(rust, "fn go_is_nil(&self)") {
		t.Fatalf("no nil WaitGroup, so no nil helper:\n%s", rust)
	}
}
