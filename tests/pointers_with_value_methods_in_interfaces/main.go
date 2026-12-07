// A pointer to a type whose methods have value receivers, &Rect{}, held in
// an interface: %T names the pointer, %v and %+v print & and the struct in a
// format with a width, and boxed into an interface{} it is still the
// pointer, which an assertion to *Rect finds.
package main

import "fmt"

type Shape interface{ Area() int }

type Rect struct{ W, H int }

func (r Rect) Area() int { return r.W * r.H }

type Named struct{ N string }

func (n *Named) Area() int { return len(n.N) }

type Label string

func (l Label) Area() int { return len(l) }

func describe(v any) string {
	switch x := v.(type) {
	case *Rect:
		return fmt.Sprintf("rect pointer %d", x.W)
	case Rect:
		return fmt.Sprintf("rect value %d", x.W)
	case Shape:
		return fmt.Sprintf("shape %d", x.Area())
	}
	return "other"
}

func main() {
	r := &Rect{1, 2}
	shapes := []Shape{r, Rect{3, 4}, &Named{"abc"}, Label("xy")}
	for i, s := range shapes {
		fmt.Printf("%d %-12T|%v|%+v|%3d\n", i, s, s, s, s.Area())
	}
	fmt.Println(fmt.Sprintf("%8T|", shapes[0]), fmt.Sprintf("%v", shapes[0]))

	var boxed any = shapes[0]
	fmt.Printf("%T %v\n", boxed, boxed)
	if p, ok := boxed.(*Rect); ok {
		p.W = 10
	}
	fmt.Println(r.W, shapes[0].Area(), boxed == any(r))
	if s, ok := boxed.(Shape); ok {
		fmt.Println("still a shape", s.Area())
	}
	for _, s := range shapes {
		fmt.Println(describe(s))
	}
}
