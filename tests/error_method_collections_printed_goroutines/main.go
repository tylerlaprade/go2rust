// A named slice or map with an Error method prints through Error wherever
// fmt meets it: wrapped by %w, held in an interface, or behind a pointer.
// Error wins over String when a type has both.
package main

import (
	"errors"
	"fmt"
	"strings"
	"sync"
)

type MultiError []error

func (m MultiError) Error() string {
	parts := make([]string, 0, len(m))
	for _, e := range m {
		parts = append(parts, e.Error())
	}
	return strings.Join(parts, "; ")
}

type FieldErrors map[string]string

func (f FieldErrors) Error() string { return fmt.Sprintf("%d field errors", len(f)) }

type Both []int

func (b Both) Error() string  { return "both-error" }
func (b Both) String() string { return "both-string" }

type PtrErr []string

func (p *PtrErr) Error() string { return "ptr " + strings.Join(*p, ",") }

var mu sync.Mutex

func main() {
	mu.Lock()
	mu.Unlock()
	m := MultiError{errors.New("a"), errors.New("b")}
	wrapped := fmt.Errorf("batch: %w", m)
	fmt.Println(wrapped)
	var target MultiError
	fmt.Println(errors.As(wrapped, &target), len(target))
	fmt.Printf("%v|%s|%q\n", m, m, m)
	f := FieldErrors{"x": "bad"}
	fmt.Println(fmt.Errorf("form: %w", f))
	var x any = f
	fmt.Println(x)
	b := Both{1}
	var y any = b
	fmt.Println(b, y, fmt.Sprintf("%v %s", y, b))
	p := &PtrErr{"q", "r"}
	fmt.Println(fmt.Errorf("p: %w", p))
	var z any = p
	fmt.Println(z)
}
