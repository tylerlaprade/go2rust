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

// A sync imported as s keeps the pointer's cell, as isSyncParam does for
// s.Mutex, so the GoMutex nil paths stay out of it (#398).
func TestRenamedSyncImportKeepsTheMutexPointerCell(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import s "sync"

func main() {
	var p *s.Mutex
	isNil := p == nil
	p = nil
	_ = isNil
}
`)
	body := rust[strings.Index(rust, "fn main()"):]
	if strings.Contains(body, "GoMutex::nil()") || strings.Contains(body, "__mutex.is_nil") {
		t.Fatalf("a renamed sync's mutex pointer is a cell, not a bare GoMutex:\n%s", body)
	}
}
