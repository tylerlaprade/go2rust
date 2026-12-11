package main

import (
	"fmt"
	"reflect"
)

func sum(xs ...int) int {
	t := 0
	for _, x := range xs {
		t += x
	}
	return t
}

func total(xs []int) int { return sum(xs...) }

func label(prefix string, parts ...any) string { return fmt.Sprint(prefix, parts) }

type Op func(...int) int

func main() {
	var f func(...int) int = sum
	var g func([]int) int = total
	fmt.Printf("%T | %T | %T\n", f, g, label)
	fmt.Println(f(1, 2, 3), g([]int{4, 5}), Op(sum)(6, 7))

	ft, gt := reflect.TypeOf(f), reflect.TypeOf(g)
	fmt.Println(ft.IsVariadic(), gt.IsVariadic(), ft == gt, ft.NumIn(), ft.In(0))
	_, isOp := any(f).(func([]int) int)
	_, isF := any(f).(func(...int) int)
	fmt.Println(isOp, isF)

	v := reflect.ValueOf(sum)
	fmt.Println(v.Call([]reflect.Value{reflect.ValueOf(1), reflect.ValueOf(2)})[0].Int())
	fmt.Println(v.Call(nil)[0].Int())
	fmt.Println(v.CallSlice([]reflect.Value{reflect.ValueOf([]int{10, 20})})[0].Int())
	lv := reflect.ValueOf(label)
	fmt.Println(lv.Call([]reflect.Value{reflect.ValueOf("p"), reflect.ValueOf(1), reflect.ValueOf("x")})[0].String())

	made := reflect.MakeFunc(reflect.TypeOf(f), func(in []reflect.Value) []reflect.Value {
		return []reflect.Value{reflect.ValueOf(in[0].Len() * 100)}
	}).Interface().(func(...int) int)
	fmt.Println(made(1, 2, 3), made())
}
