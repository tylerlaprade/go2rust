package main

import (
	"fmt"
	"reflect"
)

type Point struct{ X, Y int }

func (p Point) Sum() int              { return p.X + p.Y }
func (p Point) Scale(k int) Point     { return Point{p.X * k, p.Y * k} }
func (p *Point) Move(dx, dy int)      { p.X += dx; p.Y += dy }
func (p Point) Pair() (int, string)   { return p.X, "y" }
func (p Point) hidden() int           { return 0 }

type Summer interface{ Sum() int }

type Inner struct{ Name string }
type Outer struct {
	*Inner
	N int
}

func main() {
	p := Point{1, 2}
	v := reflect.ValueOf(p)
	fmt.Println(v.NumMethod(), v.Method(0).Type(), v.Method(1).Type())
	fmt.Println(v.MethodByName("Sum").Call(nil)[0].Int())
	out := v.MethodByName("Scale").Call([]reflect.Value{reflect.ValueOf(3)})
	fmt.Println(out[0].Interface())
	pr := v.MethodByName("Pair").Call(nil)
	fmt.Println(pr[0].Int(), pr[1].String())
	fmt.Println(v.MethodByName("hidden").IsValid(), v.MethodByName("Move").IsValid())

	// Pointer methods through an addressable value's address.
	pv := reflect.ValueOf(&p)
	fmt.Println(pv.NumMethod())
	pv.MethodByName("Move").Call([]reflect.Value{reflect.ValueOf(10), reflect.ValueOf(20)})
	fmt.Println(p)

	// A method of an interface-kind value is its dynamic value's.
	var s Summer = Point{4, 5}
	iv := reflect.ValueOf(&s).Elem()
	fmt.Println(iv.Kind(), iv.NumMethod(), iv.Method(0).Call(nil)[0].Int())

	// Iteration.
	for i := range reflect.ValueOf(3).Seq() {
		fmt.Print(i.Int(), " ")
	}
	for i, x := range reflect.ValueOf([]string{"a", "b"}).Seq2() {
		fmt.Print(i.Int(), "=", x.String(), " ")
	}
	for i, r := range reflect.ValueOf("hé!").Seq2() {
		fmt.Print(i.Int(), ":", string(rune(r.Int())), " ")
	}
	fmt.Println()

	// Channels.
	ch := make(chan int, 2)
	cv := reflect.ValueOf(ch)
	cv.Send(reflect.ValueOf(7))
	x, ok := cv.Recv()
	fmt.Println(x.Int(), ok)
	cv.Close()
	x, ok = cv.Recv()
	fmt.Println(x.Int(), ok)

	// Fields by index, through an embedded pointer.
	o := Outer{&Inner{"in"}, 1}
	f, err := reflect.ValueOf(o).FieldByIndexErr([]int{0, 0})
	fmt.Println(f.String(), err)
	_, err = reflect.ValueOf(Outer{}).FieldByIndexErr([]int{0, 0})
	fmt.Println(err)
	fmt.Println(reflect.ValueOf(o).FieldByIndex([]int{1}).Int())

	// Slices of slices and strings.
	sl := reflect.ValueOf([]int{1, 2, 3, 4, 5})
	t := sl.Slice3(1, 3, 4)
	fmt.Println(t.Len(), t.Cap(), t.Interface())
	fmt.Println(reflect.ValueOf("gopher").Slice(1, 4).String())
}
