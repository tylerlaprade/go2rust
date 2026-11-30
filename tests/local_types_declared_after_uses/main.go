package main

import "fmt"

type S []int

type step bool

type Steps int

// Level and Code are package types with methods that the functions below
// declare again without them.
type Level int

func (l Level) String() string { return fmt.Sprintf("L%d", int(l)) }

func (l Level) Double() Level { return l * 2 }

type Code int

func (c Code) Error() string { return fmt.Sprint("code ", int(c)) }

func measure(n int) int { return n + 100 }

func Run() {}

var count = 7

// A call and a variable named like a local type, before the type's
// declaration, are the package's function and variable.
func before() {
	fmt.Println(measure(1), count)
	type measure int
	type count uint8
	var m measure = 2
	var c count = 255
	c++
	fmt.Println(m*3, c)
}

// A package type named before a local type of its name is the package's.
func shadowSlice() {
	var a S = S{1}
	fmt.Println(len(a), a)
	type S []string
	b := S{"x", "y"}
	fmt.Println(len(b), b)
}

// A type a case declares is gone after the switch.
func inSwitch(v any) {
	type step string
	switch v.(type) {
	case int:
		type step float64
		var s step = 1.5
		fmt.Println("int", s*2)
	case string:
		fmt.Println("string")
	}
	var s step = "after"
	fmt.Println(s + "!")
}

func inSelect() {
	ch := make(chan int, 1)
	ch <- 3
	select {
	case v := <-ch:
		type step int
		var s step = step(v)
		fmt.Println("got", s+1)
	}
	var s step = true
	fmt.Println(s)
}

// A constant bound of a defined integer type.
func ranges() {
	const n Steps = 3
	for i := range n {
		fmt.Print(i, " ")
	}
	fmt.Println()
	type Run int
	const m Run = 2
	for j := range m {
		fmt.Printf("%v %T|", j, j)
	}
	fmt.Println()
}

// A local type has no methods, whatever the package type of its name has.
func methodless() {
	type Level int
	type Code int
	var l Level = 3
	var c Code = 4
	fmt.Println(l, c, l+1)
	fmt.Printf("%v %d %s\n", l, c, fmt.Sprint(l))
	var x any = l
	fmt.Println(x)
	n := Level(5)
	var p any = &n
	if q, ok := p.(*Level); ok {
		fmt.Println(*q, *q+1)
	}
}

func main() {
	before()
	shadowSlice()
	inSwitch(1)
	inSwitch("x")
	inSelect()
	ranges()
	methodless()
	fmt.Println(Level(2), Level(2).Double(), Code(7))
}
