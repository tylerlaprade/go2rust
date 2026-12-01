// A defined type over a basic type, declared in a function, converts,
// computes, compares and prints as one declared at package level does. One
// may be named as a Rust trait the program imports is, Display, as a
// package's Formatter is.
package main

import "fmt"

type Formatter struct{ Width int }

// Steps is ranged over. Duration takes another name in Rust, and Duration_
// is a type of the program's own beside it.
type Steps int

type Duration int

type Duration_ string

// label's Display_ is hoisted beside main's Display, which takes another
// name than Display_ for it.
func label() string {
	type Display_ string
	return string(Display_("shown"))
}

func main() {
	type Celsius float64
	type Name string
	type Count int
	type Flag bool

	var c Celsius = 21.5
	f := float64(c)*9/5 + 32
	warmer := c + 3
	fmt.Println(c, f, warmer, warmer > c)
	fmt.Printf("%.1f %v %T\n", c, warmer, c)

	n := Name("ada")
	upper := Name(string(n) + "!")
	fmt.Println(n, upper, len(n), n == "ada", n < upper)

	var total Count
	for i := 0; i < 4; i++ {
		total += Count(i)
	}
	total *= 2
	fmt.Println(total, int(total)+1, total%5)

	var on Flag = total > 10
	fmt.Println(on, !on)

	counts := map[Name]Count{n: total}
	counts[upper]++
	fmt.Println(counts[n], counts[upper], len(counts))
	list := []Celsius{c, warmer}
	fmt.Println(list, len(list))

	type Display int
	var shown Display = 7
	Display_ := 1
	fmt.Println(shown+1, Formatter{Width: int(shown)}, Display_, label())
	fmt.Printf("%v %T %+v\n", shown, shown, Formatter{3})

	// A range over a defined integer gives keys of that type.
	var steps Steps = 3
	for i := range steps {
		fmt.Print(i*2, " ")
	}
	sum := Count(0)
	for i := range total {
		sum += i
	}
	fmt.Println(sum)
	fmt.Println(fmt.Sprintf("%*d|%-*d|", total, 7, Count(3), 1))
	var d Duration = 5
	fmt.Println(d+1, Duration_("x"))

	// A binding renamed for the hoisted type it shares a name with stays
	// apart from one the program named with the suffix.
	Count_local := 2
	{
		Count := 1
		fmt.Println(Count, Count_local)
	}
}
