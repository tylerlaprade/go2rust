package main

import "fmt"

// A struct type declared in a function, boxed in an interface, is copied,
// asserted and printed as Go does (#413).

type Pkg struct{ n int }

func describe(v any) string {
	switch s := v.(type) {
	case Pkg:
		return fmt.Sprint("Pkg ", s.n)
	default:
		return fmt.Sprintf("other %v", s)
	}
}

func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done

	type T struct{ n int }
	type U struct {
		name string
		n    int
	}

	var v any = T{1}
	fmt.Println(v)
	w := v
	w = 2
	fmt.Println(v, w)
	t, ok := v.(T)
	fmt.Println(t.n, ok)
	t.n = 9
	fmt.Println(v, t)

	var u any = U{"u", 3}
	fmt.Printf("%v\n", u)
	fmt.Println(fmt.Sprint(u), describe(u), describe(Pkg{7}))
	switch s := u.(type) {
	case U:
		fmt.Println("U", s.name, s.n)
	case T:
		fmt.Println("T", s.n)
	}

	vals := map[string]any{"t": T{4}, "p": Pkg{5}}
	var x any
	x = vals["t"]
	x = "changed"
	fmt.Println(x, vals["t"], vals["p"])

	items := []any{T{6}, U{"i", 7}}
	copied := append([]any{}, items...)
	copied[0] = T{60}
	fmt.Println(items, copied)
}
