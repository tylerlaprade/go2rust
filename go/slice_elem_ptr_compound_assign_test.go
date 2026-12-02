package main

import (
	"strings"
	"testing"
)

func TestCompoundAssignThroughSliceElementPointerBorrowsTheElement(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func main() {
	ints := []int{2, 0}
	q := &ints[1]
	*q += 5
	*q++
	fmt.Println(ints)
}
`)
	for _, want := range []string{
		"let mut guard = q.as_ref().unwrap().borrow_mut(); *guard = Some(guard.as_ref().unwrap() + __rhs);",
		"let mut guard = q.as_ref().unwrap().borrow_mut(); *guard = Some(guard.as_ref().unwrap() + 1);",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
}

func TestGoroutineSliceElementPointerLocks(t *testing.T) {
	previous := globalConcurrencyDetector
	detector := NewConcurrencyDetector()
	detector.hasGoroutines = true
	SetConcurrencyDetector(detector)
	t.Cleanup(func() { SetConcurrencyDetector(previous) })
	var out strings.Builder
	generateSliceElemPtrHelper(&out)
	if !strings.Contains(out.String(), "pub fn lock(&self) -> Result<GoSliceElemMutRef<T>, std::convert::Infallible> {") {
		t.Fatalf("a goroutine's slice element pointer is locked as a cell is:\n%s", out.String())
	}
}

// TestStringAppendThroughElementPointerRunsTheOperandFirst checks that *p
// += f() with p := &s[i] runs f before it borrows the element, whose
// borrow is a copy written back when it ends (#508).
func TestStringAppendThroughElementPointerRunsTheOperandFirst(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func main() {
	words := []string{"a"}
	w := &words[0]
	suffix := func() string { words[0] = "b"; return "c" }
	*w += suffix()
	fmt.Println(words)
}
`)
	if !strings.Contains(rust, "; (*w.as_ref().unwrap().borrow_mut().as_mut().unwrap()).push_str(&__rhs); }") {
		t.Fatalf("the appended string should be staged before the element is borrowed:\n%s", rust)
	}
}

// TestElementGuardWritesBackOnlyWhatIsWritten checks that an element
// pointer's guard writes the element back only when it was written
// through, so a read, *p or atomic.LoadInt64(p), never undoes another
// goroutine's write (#508).
func TestElementGuardWritesBackOnlyWhatIsWritten(t *testing.T) {
	previous := globalConcurrencyDetector
	detector := NewConcurrencyDetector()
	detector.hasGoroutines = true
	SetConcurrencyDetector(detector)
	t.Cleanup(func() { SetConcurrencyDetector(previous) })
	var out strings.Builder
	generateSliceElemPtrHelper(&out)
	helper := out.String()
	for _, want := range []string{
		"        self.dirty = true;\n        &mut self.value",
		"    fn drop(&mut self) {\n        if !self.dirty {\n            return;\n        }",
	} {
		if strings.Count(helper, want) != 2 {
			t.Fatalf("both element guards should have %q:\n%s", want, helper)
		}
	}
}

// A sync/atomic operation that writes an element runs its read and write
// under the lock of what holds the element, held for that step only, so two
// goroutines' operations on one element don't both start from the old value
// (atomic_element_pointers_goroutines) and a guard written through by other
// code, such as a method on the element, holds no lock that another
// goroutine's write would wait on (#508).
func TestAtomicOperationsUpdateElementsUnderTheirLock(t *testing.T) {
	previous := globalConcurrencyDetector
	detector := NewConcurrencyDetector()
	detector.hasGoroutines = true
	SetConcurrencyDetector(detector)
	t.Cleanup(func() { SetConcurrencyDetector(previous) })
	var out strings.Builder
	generateSliceElemPtrHelper(&out)
	helper := out.String()
	for _, want := range []string{
		"f(values.get_mut(self.index).expect(\"nil pointer dereference\"))",
		"self.backing.update_at(self.index, &mut |value| {",
		"slot.update_dyn(&mut |value| {",
		"self.parent.atomic_update(|values| f(&mut values[index]));",
	} {
		if !strings.Contains(helper, want) {
			t.Fatalf("missing %q:\n%s", want, helper)
		}
	}
	// Two slices over one backing array have two header locks, so a step
	// on an element also takes the step lock, last.
	if strings.Count(helper, "let _step = go_elem_step_lock();") != 2 {
		t.Fatalf("an atomic update and a write-back take the step lock:\n%s", helper)
	}
	for _, unwanted := range []string{"section", "static SECTION"} {
		if strings.Contains(helper, unwanted) {
			t.Fatalf("an element guard holds no lock shared by every element (%q):\n%s", unwanted, helper)
		}
	}

	rust := transpileTypedRegression(t, `package main

import (
	"fmt"
	"sync"
	"sync/atomic"
)

func main() {
	counts := []int64{0}
	var n int64
	var wg sync.WaitGroup
	wg.Add(1)
	go func() {
		defer wg.Done()
		atomic.AddInt64(&counts[0], 1)
		atomic.AddInt64(&n, 1)
	}()
	wg.Wait()
	fmt.Println(atomic.LoadInt64(&counts[0]), atomic.LoadInt64(&n))
}
`)
	for _, want := range []string{
		"__target.atomic_update(|__value| { *__value = __value.wrapping_add(__delta); *__value })",
		// A load takes the same locks, so it does not read the element
		// while another slice's update writes it.
		"__target.atomic_update(|__value| *__value)",
		"pub trait GoAtomicUpdate<T> {",
		"impl<T> GoAtomicUpdate<T> for Arc<GoCell<Option<T>>> {",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
}

// An element of a row reached through the row's pointer is written in
// place under the lock of the array holding the row, so a write to its
// sibling in another goroutine is not undone by a copy of the row.
func TestNestedArrayElementIsWrittenInPlace(t *testing.T) {
	previous := globalConcurrencyDetector
	detector := NewConcurrencyDetector()
	detector.hasGoroutines = true
	SetConcurrencyDetector(detector)
	t.Cleanup(func() { SetConcurrencyDetector(previous) })
	var out strings.Builder
	generateSliceElemPtrHelper(&out)
	helper := out.String()
	for _, want := range []string{
		"fn update_at(&self, index: usize, f: &mut dyn FnMut(&mut T));",
		"self.parent.backing.update_at(self.parent.index, &mut |row: &mut [T; N]| f(&mut row[index]));",
		"f(&mut values[self.outer_index][index]);",
	} {
		if !strings.Contains(helper, want) {
			t.Fatalf("missing %q:\n%s", want, helper)
		}
	}
	if strings.Contains(helper, "let mut inner = self.parent.borrow_mut();") {
		t.Fatalf("a row element is not written back through a copy of the row:\n%s", helper)
	}
}

// A closure that writes through an element pointer uses its clone of the
// pointer, so the function still has the pointer after the closure
// (compound_assign_through_element_pointers).
func TestClosureWritesThroughItsCopyOfAnElementPointer(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func main() {
	ints := []int{1, 2}
	q := &ints[1]
	add := func(d int) { *q += d }
	add(3)
	fmt.Println(*q)
}
`)
	if !strings.Contains(rust, "q_closure_clone.as_ref().unwrap().borrow_mut()") {
		t.Fatalf("the closure writes through its clone of q:\n%s", rust)
	}
}
