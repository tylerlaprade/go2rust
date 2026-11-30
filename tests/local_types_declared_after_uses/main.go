package main

import "fmt"

type S []int

type step bool

type Steps int

type T bool

func id[V any](v V) V { return v }

// Level and Code are package types with methods that the functions below
// declare again without them.
type Level int

func (l Level) String() string { return fmt.Sprintf("L%d", int(l)) }

func (l Level) Double() Level { return l * 2 }

type Code int

func (c Code) Error() string { return fmt.Sprint("code ", int(c)) }

func measure(n int) int { return n + 100 }

func readValue() int { return 5 }

type Holder struct{ n int }

// A local type named like a function's Rust name, read_value for
// readValue, leaves calls to the function to the function.
func (h Holder) get() int {
	type read_value int
	v := read_value(h.n)
	return int(v) + readValue()
}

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

// A case's closing fallthrough still falls through.
func fall() {
	switch 1 {
	case 1:
		type T int
		fmt.Println(T(1))
		fallthrough
	case 2:
		fmt.Println(2)
	}
}

// A label that only break names does not keep the type from its scope.
func labeled() {
	fmt.Println(measure(1))
	type measure int
	var m measure = 3
Loop:
	for i := 0; i < 5; i++ {
		if i == 2 {
			break Loop
		}
		fmt.Println("i", i, m)
	}
}

// x, y := after the declaration assigns the x declared before it.
func redeclare() {
	x := 0
	defer func() { fmt.Println("deferred", x) }()
	fmt.Println(measure(2))
	type measure int
	x, y := id(1), measure(2)
	fmt.Println(x, y)
}

func syntax() {
	x := 1
	p := &x
	fmt.Println(0)
	type Println = int
	x, y := 2, 3
	fmt.Println(x, y)
	fmt.Printf("%#v\n", *p)
}

// A variable named like a local type its block imports takes another
// Rust name.
func bindingNamedLikeType() {
	type T int
	{
		T := 1
		fmt.Println(T)
	}
	var x T = 2
	for T := 0; T < 2; T++ {
		fmt.Print(T, " ")
	}
	fmt.Println(x)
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
	fall()
	labeled()
	redeclare()
	syntax()
	fmt.Println(T(true))
	type read_value int
	var r read_value = 2
	f := func() int { return readValue() * 2 }
	fmt.Println(r, readValue(), Holder{3}.get(), f())
	bindingNamedLikeType()
}
