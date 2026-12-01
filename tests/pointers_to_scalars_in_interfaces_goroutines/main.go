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

type counter int

// String counts its calls, through its pointer receiver.
func (c *counter) String() string { *c++; return fmt.Sprint("seen ", int(*c)) }

type label int

func (l *label) String() string {
	if l == nil {
		return "missing"
	}
	return fmt.Sprint("label ", int(*l))
}

type mark int

func (*mark) String() string { return "mark" }

type item int

var shownItems *items

// String reads the items holding it again, through shownItems.
func (i item) String() string {
	all := *shownItems
	return fmt.Sprint("item ", int(i), " of ", len(all))
}

type items []item

// both prints through Error, which fmt prefers to String.
type both int

func (b both) Error() string { return "error" }

func (b *both) String() string { return "string" }

// rank's Error returns an int, so fmt prints it through String; tagged's
// String returns a Label, not a string, so fmt prints its address.
type rank int

func (r *rank) Error() int { return 7 }

func (r *rank) String() string { return "rank" }

type Label string

type tagged int

func (t *tagged) String() Label { return "label" }

type gauge int

var current *gauge

// String reads the gauge again through current, which can be the pointer
// being printed.
func (g gauge) String() string { return fmt.Sprintf("gauge %d of %d", int(g), int(*current)) }

// shape says how fmt printed a pointer: as an address, or as & and the
// value it points to; the address itself differs from run to run. Only a
// whole 0x token is an address, so any other text still shows.
func shape(text string) string {
	switch {
	case isAddress(text):
		return "address"
	case strings.HasPrefix(text, "[") && strings.HasSuffix(text, "]"):
		return "[" + shape(text[1:len(text)-1]) + "]"
	case strings.HasPrefix(text, "{") && strings.HasSuffix(text, "}"):
		return "{" + shape(text[1:len(text)-1]) + "}"
	}
	return text
}

func isAddress(text string) bool {
	if !strings.HasPrefix(text, "0x") || strings.Trim(text[2:], "0") == "" {
		return false
	}
	for _, r := range text[2:] {
		if !strings.ContainsRune("0123456789abcdef", r) {
			return false
		}
	}
	return true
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

	k := counter(4)
	fmt.Println(any(&k))
	fmt.Println(int(k))
	var nl *label
	var nm *mark
	lb := label(3)
	fmt.Println(any(nl), any(nm), any(&lb))
	its := items{1, 2}
	shownItems = &its
	ip := shownItems
	fmt.Println(any(ip))
	bo := both(1)
	fmt.Println(any(&bo))
	rk, tg := rank(1), tagged(2)
	fmt.Println(any(&rk), shape(fmt.Sprint(any(&tg))))
}
