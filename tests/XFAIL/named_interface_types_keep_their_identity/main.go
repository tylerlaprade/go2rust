package main

import (
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"reflect"
	"strings"
)

// Every named interface type is a type of its own: in %T, in reflect,
// in type switches over composite types, and as a type argument.

type Shape interface {
	Area() float64
}

type Square struct{ S float64 }

func (s Square) Area() float64 { return s.S * s.S }

type Holder struct {
	Err   error
	Shape Shape
	Any   any
}

type Getter[T any] interface {
	Get() T
}

type box[T any] struct{ v T }

func (b box[T]) Get() T { return b.v }

func typeName[T any]() string { return reflect.TypeFor[T]().String() }

func classify(x any) string {
	switch x.(type) {
	case []error:
		return "[]error"
	case []any:
		return "[]any"
	case map[string]io.Reader:
		return "map[string]io.Reader"
	}
	return "other"
}

func main() {
	fmt.Printf("%T %T %T\n", (*error)(nil), []Shape{}, map[string]io.Reader{})
	et := reflect.TypeOf((*error)(nil)).Elem()
	fmt.Println(et, et.Kind(), et.NumMethod(), reflect.TypeOf(Square{}).Implements(reflect.TypeFor[Shape]()))
	fmt.Println(classify([]error{nil}), classify([]any{nil}), classify(map[string]io.Reader{}))
	fmt.Println(typeName[error](), typeName[Shape](), typeName[[]fmt.Stringer](), typeName[Getter[int]]())
	fmt.Printf("%#v\n", Holder{})
	fmt.Printf("%v %+v\n", Holder{Err: errors.New("e"), Shape: Square{2}}, Holder{Any: 1})
	var g Getter[string] = box[string]{"hi"}
	fmt.Println(g.Get(), reflect.TypeOf(&g).Elem())
	var r io.Reader = strings.NewReader("abc")
	var rw any = r
	_, isWriter := rw.(io.Writer)
	rr, isReader := rw.(io.Reader)
	fmt.Println(isWriter, isReader, rr == r)
	var s Shape = Square{3}
	var a any = s
	fmt.Println(a == s, s.Area())
	b, err := json.Marshal(Holder{Shape: Square{1}, Any: []int{1}})
	fmt.Println(string(b), err)
}
