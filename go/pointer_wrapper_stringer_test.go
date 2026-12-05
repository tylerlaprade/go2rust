package main

import (
	"strings"
	"testing"
)

// A *T held in one of the program's interfaces is boxed in TPtr, whose
// Display a slice or map of the interface prints its elements with. When
// *T has String() string, the element prints through it, by
// __go_pointer_text for a pointer receiver and T's Display for a value
// receiver; it printed the address.
func TestPointerWrapperDisplayCallsString(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type Rect struct{ W float64 }

func (r *Rect) Area() float64  { return r.W }
func (r *Rect) String() string { return "rect" }

type Circle struct{ R float64 }

func (c Circle) Area() float64  { return c.R }
func (c Circle) String() string { return "circle" }

type Plain struct{ N int }

func (p *Plain) Area() float64 { return 0 }

type Shape interface{ Area() float64 }

func main() {
	fmt.Println([]Shape{&Rect{1}, &Circle{2}, &Plain{3}})
}
`)
	for wrapper, want := range map[string]string{
		"RectPtr":   `Some(__v) => write!(f, "{}", __v.__go_pointer_text())`,
		"CirclePtr": `Some(__v) => write!(f, "{}", format!("{}", __v))`,
		"PlainPtr":  `Some(__v) => write!(f, "{:p}", __v as *const _)`,
	} {
		at := strings.Index(rust, "impl std::fmt::Display for "+wrapper+" {")
		if at < 0 {
			t.Fatalf("no Display for %s:\n%s", wrapper, rust)
		}
		display := rust[at:]
		display = display[:strings.Index(display, "\n}\n")]
		if !strings.Contains(display, want) {
			t.Fatalf("%s should print with %q:\n%s", wrapper, want, display)
		}
	}
}
