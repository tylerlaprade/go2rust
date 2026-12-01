package main

import (
	"strings"
	"testing"
)

// Without goroutines, as with them, a pointer method is called through a
// raw pointer to its receiver, with no borrow of the receiver's cell held
// while it runs, so a callback that reads the receiver again does not
// find it borrowed (#542, pointer_method_reads_receiver_again).
func TestPointerMethodCallHoldsNoBorrowOfTheReceiver(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type Machine struct {
	state   int
	onEnter func()
}

func (m *Machine) Fire(next int) {
	m.state = next
	m.onEnter()
}

func main() {
	m := &Machine{}
	m.onEnter = func() { fmt.Println(m.state) }
	m.Fire(1)
	var v Machine
	v.onEnter = func() { fmt.Println(v.state) }
	v.Fire(2)
}
`)
	if !strings.Contains(rust, "{ let __recv = m.clone(); let __recv_ptr: *mut Machine = { let mut __recv_guard = __recv.borrow_mut(); __recv_guard.as_mut().unwrap() as *mut Machine }; let __result = unsafe { &mut *__recv_ptr }.fire(") {
		t.Fatalf("the call takes a raw pointer to the receiver:\n%s", rust)
	}
	if !strings.Contains(rust, "{ let __recv = v.clone(); let __recv_ptr: *mut Machine = ") {
		t.Fatalf("a pointer method on a variable takes a raw pointer to it too:\n%s", rust)
	}
	for _, held := range []string{"(*m.borrow_mut().as_mut().unwrap()).fire(", "(*v.borrow_mut().as_mut().unwrap()).fire("} {
		if strings.Contains(rust, held) {
			t.Fatalf("the call holds no borrow of its receiver while fire runs (%q):\n%s", held, rust)
		}
	}
}
