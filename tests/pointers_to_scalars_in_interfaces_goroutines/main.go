package main

import (
	"fmt"
	"strings"
)

type level int

type names []string

type ratio float64

type celsius float64

func (c celsius) String() string { return fmt.Sprintf("%.1fC", float64(c)) }

type code int

func (c *code) String() string { return fmt.Sprintf("code %d", int(*c)) }

type gauge int

var current *gauge

// String reads the gauge again through current, which can be the pointer
// being printed.
func (g gauge) String() string { return fmt.Sprintf("gauge %d of %d", int(g), int(*current)) }

// shape says how fmt printed a pointer: as an address, or as & and the
// value it points to; the address itself differs from run to run.
func shape(text string) string {
	switch {
	case strings.HasPrefix(text, "0x"):
		return "address"
	case strings.HasPrefix(text, "["):
		return "[" + shape(strings.TrimPrefix(text, "[")) + "]"
	case strings.HasPrefix(text, "{"):
		return "{" + shape(strings.TrimPrefix(text, "{")) + "}"
	}
	return text
}

func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done

	x, s, b, f := 3, "s", true, 2.5
	n := level(2)
	ns := names{"a", "b"}
	r := ratio(1.5)
	temp := celsius(21.5)
	c := code(7)
	var nilInt *int
	values := []any{&x, &s, &b, &f, &n, &ns, &r, &temp, &c, nilInt}
	for _, v := range values {
		fmt.Printf("%s %T\n", shape(fmt.Sprint(v)), v)
	}

	// Inside another value a pointer prints as its address, also one to a
	// collection.
	fmt.Println(shape(fmt.Sprint([]any{&x})), shape(fmt.Sprint([]any{&ns})))
	type holder struct{ V any }
	fmt.Println(shape(fmt.Sprint(holder{&n})))

	// The same pointer prints the same address and compares equal.
	var p, q any = &n, &n
	fmt.Println(fmt.Sprint(p) == fmt.Sprint(q), p == q, p == any(&r), *(p.(*level)))
	*p.(*level) = 9
	fmt.Println(n)

	g := gauge(4)
	current = &g
	shown := current
	fmt.Println(any(shown))
}
