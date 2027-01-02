// reflect.Value.Convert converts as Go's T(x) does: between numbers,
// integers to strings, strings to and from bytes and runes, types of one
// underlying type, slices to arrays, and values to interfaces. CanConvert
// and Type.ConvertibleTo say when it would.
package main

import (
	"fmt"
	"reflect"
)

type Celsius float64

type Name string

type Point struct{ X, Y int }

type Pair struct{ X, Y int }

type Stringer interface{ String() string }

func (p Point) String() string { return fmt.Sprintf("(%d,%d)", p.X, p.Y) }

func show(v reflect.Value) {
	fmt.Printf("%v %v %v\n", v.Type(), v.Kind(), v.Interface())
}

func main() {
	show(reflect.ValueOf(300).Convert(reflect.TypeOf(int8(0))))
	show(reflect.ValueOf(-1).Convert(reflect.TypeOf(uint16(0))))
	show(reflect.ValueOf(2.75).Convert(reflect.TypeOf(0)))
	show(reflect.ValueOf(uint8(200)).Convert(reflect.TypeOf(float32(0))))
	show(reflect.ValueOf(36.6).Convert(reflect.TypeOf(Celsius(0))))
	show(reflect.ValueOf(Celsius(-40)).Convert(reflect.TypeOf(0.0)))
	show(reflect.ValueOf(complex(1, 2)).Convert(reflect.TypeOf(complex64(0))))
	show(reflect.ValueOf(65).Convert(reflect.TypeOf("")))
	show(reflect.ValueOf("héllo").Convert(reflect.TypeOf([]byte(nil))))
	show(reflect.ValueOf("héllo").Convert(reflect.TypeOf([]rune(nil))))
	show(reflect.ValueOf([]byte("abc")).Convert(reflect.TypeOf(Name(""))))
	show(reflect.ValueOf([]rune{'x', 'é'}).Convert(reflect.TypeOf("")))
	show(reflect.ValueOf(Name("ann")).Convert(reflect.TypeOf("")))
	show(reflect.ValueOf(Point{1, 2}).Convert(reflect.TypeOf(Pair{})))
	show(reflect.ValueOf([]int{1, 2, 3}).Convert(reflect.TypeOf([2]int{})))
	show(reflect.ValueOf(Point{3, 4}).Convert(reflect.TypeOf((*Stringer)(nil)).Elem()))
	show(reflect.ValueOf(map[string]int{"a": 1}).Convert(reflect.TypeOf((*any)(nil)).Elem()))

	fmt.Println(reflect.TypeOf(1).ConvertibleTo(reflect.TypeOf("")),
		reflect.TypeOf("").ConvertibleTo(reflect.TypeOf(1)),
		reflect.TypeOf(Point{}).ConvertibleTo(reflect.TypeOf(Pair{})),
		reflect.TypeOf(Pair{}).ConvertibleTo(reflect.TypeOf((*Stringer)(nil)).Elem()))
	s := reflect.ValueOf([]int{1})
	fmt.Println(s.CanConvert(reflect.TypeOf([1]int{})), s.CanConvert(reflect.TypeOf([2]int{})))

	// A map key of a named string type, as encoding/json converts one.
	key := reflect.ValueOf("k").Convert(reflect.TypeOf(Name("")))
	m := reflect.MakeMap(reflect.TypeOf(map[Name]int{}))
	m.SetMapIndex(key, reflect.ValueOf(7))
	fmt.Println(m.Interface())

	defer func() { fmt.Println("recovered:", recover()) }()
	reflect.ValueOf("x").Convert(reflect.TypeOf(0))
}
