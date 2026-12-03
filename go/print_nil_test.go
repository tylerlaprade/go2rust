package main

import (
	"strings"
	"testing"
)

// fmt prints <nil> for a nil error. The print site must not unwrap the
// handle, which panics when the error is nil.
func TestPrintingAnErrorPrintsNilAsNil(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func find() error { return nil }

func main() {
	err := find()
	fmt.Println(err)
	fmt.Printf("%v\n", err)
	fmt.Println(find())
}
`)

	want := `{ let __text = match err.borrow().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }`
	if got := strings.Count(rust, want); got != 2 {
		t.Fatalf("want the nil-safe print of err twice, got %d in:\n%s", got, rust)
	}
	if !strings.Contains(rust, `{ let __text = match find().borrow().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }`) {
		t.Fatalf("a call that returns an error must print nil-safely too:\n%s", rust)
	}
	if strings.Contains(rust, "err.borrow().as_ref().unwrap()") {
		t.Fatalf("printing must not unwrap an error that may be nil:\n%s", rust)
	}
}

// fmt prints a pointer to a struct as & and the struct, a nil one as <nil>,
// and one whose type has a String or Error method through that method.
func TestPrintingAPointerFollowsItsMethodSet(t *testing.T) {
	// A String with a pointer receiver isn't Point's own, so the pointee's
	// text is __go_pointer_text (#467). An Error is Point's Display.
	for name, test := range map[string]struct {
		method string
		text   string
	}{
		"no method":               {"", `format!("&{}", __value)`},
		"value receiver String":   {"func (p Point) String() string { return \"p\" }", `format!("{}", __value)`},
		"pointer receiver String": {"func (p *Point) String() string { return fmt.Sprint(p.X) }", "__value.__go_pointer_text()"},
		"pointer receiver Error":  {"func (p *Point) Error() string { return fmt.Sprint(p.X) }", `format!("{}", __value)`},
		"unrelated method":        {"func (p *Point) Name() string { return \"p\" }", `format!("&{}", __value)`},
		"String with a parameter": {"func (p *Point) String(prefix string) string { return prefix }", `format!("&{}", __value)`},
	} {
		t.Run(name, func(t *testing.T) {
			rust := transpileTypedRegression(t, `package main

import "fmt"

type Point struct{ X int }

`+test.method+`

func main() {
	p := &Point{1}
	fmt.Println(p)
}
`)
			want := `{ let __text = match { let __pointee = (*p.borrow()).clone(); __pointee } { Some(__value) => ` + test.text + `, None => "<nil>".to_string() }; __text }`
			if !strings.Contains(rust, want) {
				t.Fatalf("missing %q in:\n%s", want, rust)
			}
		})
	}
}

// A String written for a nil receiver, as one that compares its receiver
// with nil is, prints a nil pointer too: fmt calls it, so the print goes
// through the method's nil-receiver helper with the pointer.
func TestPrintingAPointerCallsANilAwareString(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type Point struct{ X int }

func (p *Point) String() string {
	if p == nil {
		return "none"
	}
	return "p"
}

func main() {
	p := &Point{1}
	fmt.Println(p)
}
`)
	want := `{ let __pointer = p.clone(); let v = &__pointer; (*__go_nil_recv_point_string(v.clone()).borrow().as_ref().unwrap()).clone() }`
	if !strings.Contains(rust, want) {
		t.Fatalf("missing %q in:\n%s", want, rust)
	}
}

// The handle is released before the next argument is evaluated, so the same
// locked error can be printed twice in one call.
func TestPrintingALockedErrorTwiceReleasesItBetweenArguments(t *testing.T) {
	rust := transpileTypedConcurrentRegression(t, `package main

import "fmt"

func find() error { return nil }

func main() {
	done := make(chan bool, 1)
	go func() { done <- true }()
	<-done
	err := find()
	fmt.Printf("%v %s\n", err, err)
}
`)

	want := `{ let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }`
	if got := strings.Count(rust, want); got != 2 {
		t.Fatalf("want two self-contained prints of err, got %d in:\n%s", got, rust)
	}
}

// "var err error = value" boxes a struct or pointer that implements error,
// as an assignment to an error variable does.
func TestErrorVariableDeclaredFromAConcreteErrorIsBoxed(t *testing.T) {
	for name, source := range map[string]string{
		"pointer receiver": `package main

type Broken struct{ Why string }

func (b *Broken) Error() string { return b.Why }

func main() {
	var err error = &Broken{"y"}
	_ = err
}
`,
		"value receiver": `package main

type Broken struct{ Why string }

func (b Broken) Error() string { return b.Why }

func main() {
	var err error = Broken{"y"}
	_ = err
}
`,
	} {
		t.Run(name, func(t *testing.T) {
			rust := transpileTypedRegression(t, source)
			want := "let mut err: Rc<RefCell<Option<Rc<dyn StdError>>>> = Rc::new(RefCell::new(Some(Rc::new(Broken {"
			if !strings.Contains(rust, want) {
				t.Fatalf("missing %q in:\n%s", want, rust)
			}
			if !strings.Contains(rust, ") as Rc<dyn StdError>)));") {
				t.Fatalf("the value must be boxed as an error:\n%s", rust)
			}
		})
	}
}

// An interface that embeds error implements error too, but its value is not
// a struct. The initializer must leave it to the interface conversion.
func TestErrorVariableDeclaredFromAnInterfaceIsNotBoxedAsAStruct(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

type Detailed interface {
	error
	Detail() string
}

type Timeout struct{ Seconds int }

func (t Timeout) Error() string  { return "timeout" }
func (t Timeout) Detail() string { return "detail" }

func main() {
	var d Detailed = Timeout{3}
	var err error = d
	_ = err
}
`)

	if strings.Contains(rust, "as_ref().unwrap()).clone()) as Box<dyn StdError>") {
		t.Fatalf("an interface value must not be boxed as a concrete error:\n%s", rust)
	}
}
