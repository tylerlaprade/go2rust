package main

import (
	"strings"
	"testing"
)

// Without goroutines, panic(v) for v other than a string raises v's text
// and keeps v for recover(), which gives v back: r.(*T) and r.(error) of a
// recovered panic find the value (#629).
func TestSingleThreadPanicKeepsItsValueForRecover(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import (
	"errors"
	"fmt"
)

type T struct{ A int }

func try(f func()) (r any) {
	defer func() { r = recover() }()
	f()
	return nil
}

func main() {
	r := try(func() { panic(&T{1}) })
	fmt.Println(r.(*T).A)
	r = try(func() { panic(errors.New("x")) })
	fmt.Println(r)
	r = try(func() { panic("text") })
	fmt.Println(r)
}
`)
	for _, want := range []string{
		"fn go_panic_value(__value: Box<dyn Any>, __text: String) -> ! {",
		"{ let __panic_value: Box<dyn Any> = Box::new(Rc::new(RefCell::new(Some(T {",
		"let __panic_text = format_any(__panic_value.as_ref()); go_panic_value(__panic_value, __panic_text) }",
		"if let Some((__text, __value)) = __GO_PANIC_VALUE.with(|slot| slot.borrow_mut().take()) {",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
	if got := strings.Count(rust, "go_panic_value(__panic_value, __panic_text)"); got != 2 {
		t.Fatalf("the pointer and the error should be raised with their values, the string as itself; got %d:\n%s", got, rust)
	}
}
