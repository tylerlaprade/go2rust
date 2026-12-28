// Copyright line: a header that stands apart from the package comment.
// It has a second line.

//go:build !skip_comments

/*
Package main holds a comment in every place Go allows one.

A block that Go indents is an example:

	total := add(1, 2)
	println(total)

The text goes on after the example.
*/
package main

// before the imports
import (
	// above an import
	"comments/inner" // beside an import
	// before the import list closes
)

// A detached note between declarations, followed by a blank line.

// Celsius is a temperature.
type Celsius float64 // beside a newtype

// Reading is one measurement.
//
// Its doc comment has a blank line and a list:
//   - first
//   - second
type Reading struct {
	// Station names where it was taken.
	Station string
	Degrees Celsius // beside a field
	/* a block comment above a field */
	Low, High   Celsius // beside two fields declared together
	inner.Shape         // beside an embedded field
	// before the struct closes
}

// Describer says what something is.
type Describer interface {
	// Describe returns a short description.
	Describe() string // beside an interface method
	// Zebra sorts last and is declared second.
	Zebra()
	// before the interface closes
}

type (
	// Pair is declared in a group of types.
	//
	// A doc comment that holds a fence is not Rust documentation:
	// ```
	// let x = 1;
	// ```
	Pair struct{ A, B int } // beside a type in a group

	// Alias is another name for Pair.
	Alias = Pair
	// before the type group closes
)

// MaxReadings is a single constant with a doc comment.
const MaxReadings = 3 // beside a single constant

// Levels of alarm, declared together.
const (
	// Quiet means nothing is wrong.
	Quiet = iota // beside the first constant
	Loud         // beside the second constant
	Deafening
	// before the constant group closes
)

// started counts the calls of start.
var started int // beside a single variable

var (
	// names holds every station.
	names = []string{
		"north", // beside the first element
		// above the second element
		"south",
		/* before the list closes */
	}
	spare = 0 // beside a variable in a group
)

// Describe implements Describer.
//
//go:noinline
func (r Reading) Describe() string { // beside a method's opening brace
	// above a return
	return r.Station // beside a return
} // beside a method's closing brace

// Zebra implements Describer.
func (r Reading) Zebra() {
	// the only thing in this body is a comment
}

//go:noinline
func add(a int, // beside the first parameter
	b int, // beside the last parameter
) int {
	return a + /* inside an expression */ b
}

// classify shows comments around every kind of branch.
func classify(n int) string {
	// above an if
	if n < 0 { // beside an if's opening brace
		return "negative"
		// after the last statement of a block
	} else if n == 0 { // beside an else if
		return "zero"
	} else { // beside an else
		// only a comment in the else
	}
	// above a switch
	switch { // beside a switch
	// above the first case
	case n < 10: // beside a case
		return "small"
	// above the default, which Go writes in the middle
	default:
		// inside the default
		return "large"
	// above the last case
	case n < 100:
		return "medium"
		// before the switch closes
	}
}

// loops shows comments around loops, labels and jumps.
func loops() int {
	total := 0 // beside a short declaration
	// above a three-part loop
	for i := 0; i < 3; i++ { // beside a loop's opening brace
		total += i // beside an assignment
		// before the loop body closes
	}
	// above a labeled loop
outer: // beside a label
	for _, name := range names { // beside a range
		for range 2 {
			if name == "south" {
				break outer // beside a break
			}
			// commented-out code stays as it is:
			// total = total * 2
			total++ // beside an increment
		}
	}
	/*
		A block comment over several lines,
		with /* an opening that Go does not nest,
		and a line that ends here.
	*/
	return total
}

// kinds shows comments in a type switch and a select.
func kinds(v any, ready chan int) string {
	switch x := v.(type) { // beside a type switch
	// above a type case
	case int:
		_ = x // beside a use of the bound value
		return "int"
	case string, Celsius: // beside a case of two types
		return "text"
	default: // beside a default
		// inside a type switch's default
	}
	select { // beside a select
	// above a receive case
	case n := <-ready: // beside a receive case
		_ = n
		return "ready"
	// above a select's default
	default:
		return "waiting"
		// before the select closes
	}
}

// start shows comments around function literals, defer and go.
func start() (result int) {
	started++
	// above a defer
	defer func() { // beside a deferred literal
		// inside a deferred literal
		result++ // beside a statement in a literal
	}() // beside a deferred call
	done := make(chan int)
	// above a go statement
	go func() {
		done <- add(
			1, // beside a call's first argument
			// above a call's second argument
			2,
		) // beside a multi-line call
	}()
	reading := Reading{
		Station: "north", // beside a struct literal's field
		// above a struct literal's field
		Degrees: 21.5,
	}
	_ = reading
	readings := map[string]Reading{
		// above a map literal's entry
		"north": {Degrees: 1}, // beside a map literal's entry
	}
	_ = readings
	sparse := [5]int{
		// above an array literal's element
		3: 9, // beside an array literal's element
		// after an array literal's last element
	}
	_ = sparse
	// a local type has a doc comment too
	type local struct {
		n int // beside a local type's field
	}
	_ = local{}
	return <-done // beside a receive
	// after a return, before the function closes
}

func sum(first int, rest ...int) int {
	for _, n := range rest {
		first += n
	}
	return first
}

func arguments() int {
	list := []int{
		1,
		// above a short element
		2,
	}
	list = append(list, // beside an appended slice
		3, // beside an appended value
		// above an appended value
		4,
	)
	total := sum(
		// above a first argument
		5,
		// above a variadic argument
		6, 7, /* beside an argument on a shared line */
		// before the arguments close
	)
	total += sum(1, func() int {
		// inside an argument's function
		return 2
	}(), // beside an argument of several lines
		3)
	println(total, // beside a printed value
		len(list))
	return max(total, // beside a compared value
		// above a compared value
		8)
}

func main() {
	println(arguments())
	// unsafe { *p } and #[cfg(test)] are only words in a comment.
	println(classify(-1), classify(0), classify(5), classify(50), classify(500))
	println(loops(), kinds(1, nil), kinds("a", nil), kinds(1.5, nil))
	println(start(), started, add(MaxReadings, Deafening), spare)
	var d Describer = Reading{Station: "north"} // a comment with a tab	inside and ünïcödé
	println(d.Describe(), inner.Area(inner.Shape{Width: 2, Height: 3}), system())
	d.Zebra()
	/// three slashes in Go are not a Rust doc comment
	println()
	// ``` a fence in a plain comment changes nothing
	//! nor is a slash, a slash and a bang, even last in a block
}

// a comment after the last declaration
