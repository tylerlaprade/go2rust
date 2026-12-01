package main

import (
	"strings"
	"testing"
)

// A *sync.Mutex is held as a bare GoMutex, so its nil is GoMutex::nil():
// a nil field in a literal, a nil assignment, a zero-value variable, and
// comparisons with nil or another mutex all use the GoMutex's own nil
// rather than a nil cell (#377).
func TestNilMutexPointerUsesTheGoMutexNil(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "sync"

type K struct {
	Name string
	Mu   *sync.Mutex
}

func main() {
	same := K{"y", nil} == K{"y", nil}
	mu := &sync.Mutex{}
	d := K{"w", mu}
	d.Mu = nil
	var local *sync.Mutex
	isNil := local == nil
	local = mu
	equal := local == mu
	local = nil
	_, _, _ = same, isNil, equal
}
`)
	body := rust[strings.Index(rust, "fn main()"):]
	for _, want := range []string{
		"mu: GoMutex::nil()",
		".mu = GoMutex::nil(); }",
		"let mut local: GoMutex = GoMutex::nil();",
		"__mutex.is_nil }",
		"GoMutex::go_ptr_eq(&__left, &__right) }",
		"{ local = GoMutex::nil(); }",
	} {
		if !strings.Contains(body, want) {
			t.Fatalf("missing %q:\n%s", want, body)
		}
	}
	if strings.Contains(body, "RefCell::new(None)") {
		t.Fatalf("a nil *sync.Mutex should not be a nil cell:\n%s", body)
	}
}

// A sync imported as s is sync: s.Mutex is the bare GoMutex, with its
// own nil (#398).
func TestRenamedSyncImportGetsTheBareMutex(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import s "sync"

func main() {
	var p *s.Mutex
	isNil := p == nil
	p = &s.Mutex{}
	p = nil
	_ = isNil
}
`)
	body := rust[strings.Index(rust, "fn main()"):]
	for _, want := range []string{"let mut p: GoMutex = GoMutex::nil();", "__mutex.is_nil", "{ p = GoMutex::nil(); }"} {
		if !strings.Contains(body, want) {
			t.Fatalf("missing %q:\n%s", want, body)
		}
	}
	if strings.Contains(rust, "s_Mutex") {
		t.Fatalf("s.Mutex should be sync.Mutex's GoMutex:\n%s", rust)
	}
}

// var mu *sync.Mutex is a bare GoMutex: once a mutex is assigned, Lock
// guards it as it is, not through a cell (#398).
func TestLocalMutexPointerLocksAsItIs(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "sync"

func main() {
	var p *sync.Mutex
	p = &sync.Mutex{}
	p.Lock()
	p.Unlock()
}
`)
	body := rust[strings.Index(rust, "fn main()"):]
	if strings.Contains(body, "(*p.") || !strings.Contains(body, "= p.clone(); let __mutex_guard_") {
		t.Fatalf("p should be locked as the GoMutex it is:\n%s", body)
	}
}
