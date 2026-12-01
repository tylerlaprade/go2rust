package main

import "fmt"

type counter int

// String has a pointer receiver and writes through it.
func (c *counter) String() string {
	*c++
	return fmt.Sprintf("c%d", int(*c))
}

type level int

func (l level) String() string { return fmt.Sprintf("level %d", int(l)) }

type code string

// Error is written for a nil receiver too.
func (c *code) Error() string {
	if c == nil {
		return "no code"
	}
	return "a code"
}

type flag bool

func (flag) String() string { return "flag" }

type box struct{ n counter }

// A pointer to a defined scalar given to fmt itself prints through its
// String or Error method (#540).
func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done
	k := counter(4)
	fmt.Println(&k)
	fmt.Println(int(k))
	p := &k
	fmt.Println(p)
	fmt.Println(int(k))
	l := level(2)
	fmt.Println(&l, l)
	fmt.Printf("%v %s|%d\n", &l, &l, l)
	s := fmt.Sprint(&l)
	fmt.Println(s)
	c := code("x")
	fmt.Println(&c)
	var none *code
	fmt.Println(none)
	var nl *level
	fmt.Println(nl)
	f := flag(true)
	fmt.Println(&f)
	b := box{n: 9}
	fmt.Println(&b.n)
	fmt.Println(int(b.n))
}
