package main

import (
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

// These tests cover the transpiler fixes that translating the context
// package from source needed. Each one has a matching end-to-end fixture.

func TestCommaOkTypeAssertionToChannelDowncastsTheHandle(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

func check(e any, want chan int) (chan int, bool) {
	f, ok := e.(chan int)
	return f, ok && f == want
}
`)

	if !strings.Contains(rust, "downcast_ref::<GoChannel<i64>>()") {
		t.Fatalf("comma-ok assertion to a channel should downcast to the channel handle:\n%s", rust)
	}
	if !strings.Contains(rust, "(<GoChannel<i64>>::default(), false)") {
		t.Fatalf("failed comma-ok assertion to a channel should yield a nil channel:\n%s", rust)
	}
	if !strings.Contains(rust, "impl<T> PartialEq for GoChannel<T>") || !strings.Contains(rust, "std::sync::Arc::ptr_eq(&self.shared, &other.shared)") {
		t.Fatalf("channel equality should compare the shared channel handle:\n%s", rust)
	}
}

func TestMutexUnlockInTerminatingBranchKeepsTheGuardForTheFallthroughPath(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "sync"

type box struct {
	mu   sync.Mutex
	done bool
}

func (b *box) finish() bool {
	b.mu.Lock()
	if b.done {
		b.mu.Unlock()
		return false
	}
	b.done = true
	b.mu.Unlock()
	return true
}
`)

	drops := regexp.MustCompile(`std::mem::drop\((__mutex_guard_\d+)\);`).FindAllStringSubmatch(rust, -1)
	if len(drops) != 2 || drops[0][1] != drops[1][1] {
		t.Fatalf("both unlocks should drop the one guard from the Lock call (got %v):\n%s", drops, rust)
	}
	if strings.Contains(rust, ".mu.unlock()") {
		t.Fatalf("the fallthrough unlock should drop the guard, not unlock the mutex a second time:\n%s", rust)
	}
}

func TestFuncLitPassedInAssignmentToCapturedPointerClonesInsideTheLiteral(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

type timer struct{ fn func() }

type ctx struct {
	t     *timer
	count int
}

func after(f func()) *timer { return &timer{fn: f} }

func run() int {
	c := &ctx{}
	c.t = after(func() { c.count++ })
	c.t.fn()
	return c.count
}
`)

	inner := strings.Index(rust, "let c_closure_clone_closure_clone = c_closure_clone.clone(); Rc::new(move ||")
	if inner == -1 {
		t.Fatalf("closure should move its own clone of the captured pointer:\n%s", rust)
	}
	store := strings.Index(rust, "(*c_closure_clone.borrow_mut().as_mut().unwrap()).t = new_val;")
	if store == -1 || store < inner {
		t.Fatalf("assignment target should still use the outer capture after the closure moves its clone:\n%s", rust)
	}
}

func TestAtomicValueStubChecksStoredTypes(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "sync/atomic"

type c struct{ done atomic.Value }

func (x *c) channel() chan struct{} {
	if d := x.done.Load(); d != nil {
		return d.(chan struct{})
	}
	d := make(chan struct{})
	x.done.Store(d)
	return d
}
`)

	for _, want := range []string{
		"pub fn compare_and_swap",
		"pub fn swap",
		`panic!("sync/atomic: store of nil value into Value")`,
		`panic!("sync/atomic: store of inconsistently typed value into Value")`,
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("atomic.Value stub should contain %q:\n%s", want, rust)
		}
	}
}

func TestTypeSwitchLocalInterfaceCaseIsImplementedForImportedStdlibTypes(t *testing.T) {
	tempDir := t.TempDir()
	writeTestFile(t, filepath.Join(tempDir, "go.mod"), "module example.com/stringify\n\ngo 1.24\n")
	writeTestFile(t, filepath.Join(tempDir, "main.go"), `package main

import (
	"fmt"
	"time"
)

type stringer interface{ String() string }

func stringify(v any) string {
	if s, ok := v.(stringer); ok {
		return s.String()
	}
	switch s := v.(type) {
	case stringer:
		return s.String()
	}
	return "?"
}

func main() {
	fmt.Println(stringify(time.Second))
}
`)

	generator := NewProjectGenerator([]string{filepath.Join(tempDir, "main.go")})
	if err := generator.Generate(); err != nil {
		t.Fatalf("Generate() error = %v", err)
	}

	mainRS := mustReadFile(t, filepath.Join(tempDir, "main.rs"))
	// time.Duration is Duration_ in Rust, apart from std::time::Duration.
	if !strings.Contains(mainRS, "impl stringer for time::r#mod::Duration_ ") {
		t.Fatalf("local interface used in a type switch should be implemented for imported stdlib types:\n%s", mainRS)
	}
	if !strings.Contains(mainRS, "time::r#mod::Duration_::string(self)") && !strings.Contains(mainRS, "<time::r#mod::Duration_>::string(self") {
		t.Fatalf("external local interface methods should call the inherent method explicitly, not recurse:\n%s", mainRS)
	}
}

func TestAtomicValueCopiesInterfaceValuesAndComparesPayloads(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "sync/atomic"

func run() (any, bool) {
	var v atomic.Value
	var x any = 10
	v.Store(x)
	x = 20
	y := v.Load()
	return y, v.CompareAndSwap(10, 11)
}
`)

	for _, want := range []string{
		".store(go_any_handle_copy(&x.clone()));",
		"let mut y = go_any_handle_copy(&{ let __recv = v.clone(); let __recv_ptr: *mut atomic_Value = ",
		"let __result = unsafe { &mut *__recv_ptr }.load(); __result });",
		"(Some(stored), Some(old)) => Self::__go_values_eq(stored.as_ref(), old.as_ref()),",
		`panic!("go2rust: atomic.Value.CompareAndSwap cannot compare values of this type yet")`,
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("atomic.Value should copy interface values and compare payloads; missing %q:\n%s", want, rust)
		}
	}
}

func TestAtomicValueCopyHasItsOwnSlotAndCompareAndSwapChecksTypes(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "sync/atomic"

func run() bool {
	var v atomic.Value
	w := v
	v.Store(1)
	_ = w
	return v.CompareAndSwap(1, nil)
}
`)
	for _, want := range []string{
		"impl Clone for atomic_Value {",
		"Self { __go_slot: std::rc::Rc::new(std::cell::RefCell::new(stored)) }",
		`panic!("sync/atomic: compare and swap of nil value into Value")`,
		`panic!("sync/atomic: compare and swap of inconsistently typed values")`,
		`panic!("sync/atomic: compare and swap of inconsistently typed value into Value")`,
		"compare_and_swap(Rc::new(RefCell::new(Some(Box::new(1i64) as Box<dyn Any>))), Rc::new(RefCell::new(None::<Box<dyn Any>>)))",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
	if strings.Contains(rust, "#[derive(Clone)]\npub struct atomic_Value") {
		t.Fatalf("a copy of an atomic.Value should not share its slot:\n%s", rust)
	}
}

func TestFuncValueCopyReleasesItsBorrowBeforeTheCall(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

func invoke(g func()) { g() }

func run() {
	var f func()
	f = func() { f = nil }
	invoke(f)
}
`)
	if !strings.Contains(rust, "invoke(Rc::new(RefCell::new({ let __func_value = (*f.borrow()).clone(); __func_value })))") {
		t.Fatalf("the func value's copy should end its borrow before the call:\n%s", rust)
	}
}
