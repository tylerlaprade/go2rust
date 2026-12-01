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

// A String method formats on its own: a %v in it prints no field names,
// even when a %+v calls it.
type Label struct{ inner any }

func (l Label) String() string { return fmt.Sprintf("%v", l.inner) }

type Line struct{ inner any }

func (l Line) String() string { return fmt.Sprint(l.inner) }

func show(v any) string { return fmt.Sprintf("%v", v) }

// A struct's map of interfaces is in the struct's own scope.
type MapHolder struct{ M map[string]any }

type MapLabel struct{ Inner MapHolder }

func (l MapLabel) String() string { return fmt.Sprintf("%v", l.Inner) }

// A format known only at run time prints with its own verbs too.
type RuntimeLabel struct{ inner any }

func (l RuntimeLabel) String() string {
	format := "%v"
	return fmt.Sprintf(format, l.inner)
}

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

	var label any = Label{inner: Point{1, 2}}
	fmt.Printf("%+v\n", label)
	var line any = Line{inner: Point{3, 4}}
	fmt.Printf("%+v %+v\n", line, show(x))
	fmt.Printf("%+v\n", "format_any")
	// Sprint inside a %+v prints its operand as %v does.
	fmt.Printf("%+v %+v\n", fmt.Sprint(x), x)
	var runtime any = RuntimeLabel{inner: Point{5, 6}}
	fmt.Printf("%+v\n", runtime)
	var mapLabel any = MapLabel{MapHolder{map[string]any{"p": Point{7, 8}}}}
	fmt.Printf("%+v %+v\n", mapLabel, MapHolder{map[string]any{"q": Point{9, 9}}})
}
