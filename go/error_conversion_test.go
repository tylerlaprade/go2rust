package main

import (
	"strings"
	"testing"
)

// error(x) is the handle an error variable holds, for an error and for a
// value of a type that implements error, and var x error = err gives x a
// handle of its own (#640).
func TestErrorConversionsAndErrorVarInitializer(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import (
	"errors"
	"fmt"
)

type MyErr struct{ Code int }

func (e MyErr) Error() string { return fmt.Sprint("code ", e.Code) }

func back(e error) error { return error(e) }

func main() {
	base := errors.New("base")
	e := error(MyErr{1})
	var x error = base
	fmt.Println(back(base), e, x)
}
`)
	for _, want := range []string{
		"let __err_source = e.clone(); let __err_copy = (*__err_source.borrow()).clone(); Rc::new(RefCell::new(__err_copy))",
		"let mut x: Rc<RefCell<Option<Rc<dyn StdError>>>> = { let __err_source = base.clone(); let __err_copy = (*__err_source.borrow()).clone(); Rc::new(RefCell::new(__err_copy)) };",
		"let mut e = Rc::new(RefCell::new(Some(Rc::new(MyErr { code: Rc::new(RefCell::new(Some(1))), ..Default::default() }) as Rc<dyn StdError>)));",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("expected %q in:\n%s", want, rust)
		}
	}
}
