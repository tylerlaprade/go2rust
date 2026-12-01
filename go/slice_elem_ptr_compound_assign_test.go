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

// An element guard enters the write section when it is first written
// through and reads its element again there, so two sync/atomic operations
// on one element in two goroutines don't both start from the old value
// (atomic_element_pointers_goroutines).
func TestElementGuardWritesInTheWriteSection(t *testing.T) {
	previous := globalConcurrencyDetector
	detector := NewConcurrencyDetector()
	detector.hasGoroutines = true
	SetConcurrencyDetector(detector)
	t.Cleanup(func() { SetConcurrencyDetector(previous) })
	var out strings.Builder
	generateSliceElemPtrHelper(&out)
	helper := out.String()
	if strings.Count(helper, "            self.section = Some(go_elem_write_section());\n") != 2 {
		t.Fatalf("both element guards enter the section on their first write:\n%s", helper)
	}
	for _, want := range []string{
		"self.value = self.slice.lock().unwrap().as_ref().and_then(|values| values.get(self.index).cloned());",
		"self.value = self.backing.borrow_at(self.index);",
		"if depth > 0 {\n        return GoElemWriteSection { _guard: None };",
	} {
		if !strings.Contains(helper, want) {
			t.Fatalf("missing %q:\n%s", want, helper)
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
