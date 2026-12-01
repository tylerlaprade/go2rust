package main

import "fmt"

type tag string

type text struct{ s string }

// next changes t.s, which t.s += t.next() appends to.
func (t *text) next() string {
	t.s = "b"
	return "c"
}

var global = "g"

func bump() string {
	global = "h"
	return "i"
}

var (
	order  []string
	picked = "a"
	count  = 1
	boxed  = text{s: "x"}
)

// pickS, pickN and pickBox return the targets of compound assignments,
// and tail and step their right-hand sides: Go calls each target's
// function first.
func pickS() *string {
	order = append(order, "pickS")
	return &picked
}

func pickN() *int {
	order = append(order, "pickN")
	return &count
}

func pickBox() *text {
	order = append(order, "pickBox")
	return &boxed
}

func tail() string {
	order = append(order, "tail")
	return "b"
}

func step() int {
	order = append(order, "step")
	return 2
}

var (
	first, second = 1, 10
	slots         = []*int{&first}
	holder        = &struct{ p *int }{p: &first}
)

// slotAt and swap stand for the calls in *slots[slotAt()] += swap() and
// *where().p += swap(): Go calls slotAt or where, then swap, and only then
// reads the pointer, which swap has replaced.
func slotAt() int {
	order = append(order, "slotAt")
	return 0
}

func where() *struct{ p *int } {
	order = append(order, "where")
	return holder
}

func swap() int {
	order = append(order, "swap")
	slots[0] = &second
	holder.p = &second
	return 2
}

// s += f(), where f reads or assigns s: Go appends f's result to the value
// s holds once f returns (#512).
func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done
	str := "x"
	grow := func() string { str = "y"; return "z" }
	str += grow()
	fmt.Println(str)

	str += str
	fmt.Println(str)

	read := func() string { return str + "!" }
	str += read()
	fmt.Println(str)

	t := &text{s: "a"}
	t.s += t.next()
	fmt.Println(t.s)

	ss := []string{"p", "q"}
	at := func() int { return 1 }
	set := func() string { ss[1] = "r"; return "s" }
	ss[at()] += set()
	fmt.Println(ss)

	global += bump()
	fmt.Println(global)

	p := &str
	*p += grow()
	fmt.Println(str, *p)

	*pickS() += tail()
	*pickN() += step()
	(*pickN())++
	pickBox().s += tail()
	fmt.Println(picked, count, boxed.s, order)
	order = nil
	*slots[slotAt()] += swap()
	*where().p += swap()
	picked += (tail())
	picked += "!"
	fmt.Println(first, second, picked, order)

	n := tag("m")
	more := func() tag { n = "n"; return "o" }
	n += more()
	fmt.Println(n)
}
