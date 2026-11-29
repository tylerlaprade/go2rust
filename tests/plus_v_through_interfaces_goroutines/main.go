// %+v prints the field names of a struct that an interface holds, as it
// does for a struct printed directly, however deep the interface is (#330),
// here with a goroutine printing one too.
package main

import "fmt"

type Point struct{ X, Y int }

type R struct{ V any }

type Box struct {
	Items []any
	Label string
}

type Inner struct{ N int }

type Outer struct {
	In  Inner
	Any any
}

func main() {
	fmt.Printf("%+v\n", R{Point{3, 4}})
	var x any = Point{1, 2}
	fmt.Printf("%+v\n", x)
	fmt.Printf("%+v\n", map[string]any{"p": Point{5, 6}})
	fmt.Printf("%+v %v\n", x, x)
	fmt.Println(fmt.Sprintf("%+v", []any{Point{7, 8}, "s", 3}))
	fmt.Printf("%+v\n", Box{Items: []any{Point{1, 1}}, Label: "b"})
	var nested any = R{R{Point{9, 9}}}
	fmt.Printf("%+v|%v\n", nested, nested)
	fmt.Printf("%+v\n", Outer{In: Inner{2}, Any: Inner{3}})
	var empty any = R{}
	fmt.Printf("%+v %+v\n", empty, R{nil})
	fmt.Printf("%v\n", R{Point{3, 4}})

	done := make(chan string)
	go func() { done <- fmt.Sprintf("%+v", x) }()
	fmt.Println(<-done)
}
