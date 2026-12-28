package main

import (
	"fmt"
	"reflect"
)

type point struct{ x, y int }

func spread(from int, by float64) (a, b, c, d int, e, f, g, h float64, i, j string, k, l, m bool, n point, o []int, p error, q any, r uint8) {
	return from, from + 1, from + 2, from + 3, by, by * 2, by * 3, by * 4, "i", "j", from > 0, by > 0, true, point{from, from * 2}, []int{from}, nil, by, uint8(from)
}

type spreader struct{ from int }

func (s spreader) Spread(by float64) (a, b, c, d int, e, f, g, h float64, i, j string, k, l, m bool, n point, o []int, p error, q any, r uint8) {
	return spread(s.from, by)
}

func show(results []reflect.Value) {
	for _, r := range results {
		fmt.Print(r, " ")
	}
	fmt.Println(len(results))
}

func main() {
	fmt.Println(spread(4, 0.5))
	held := spread
	fmt.Println(held(-5, 1.5))
	fmt.Println(spreader{6}.Spread(2.5))
	var x any = held
	fmt.Printf("%T\n", x)
	arguments := []reflect.Value{reflect.ValueOf(7), reflect.ValueOf(3.5)}
	show(reflect.ValueOf(x).Call(arguments))
	var spreads interface {
		Spread(float64) (a, b, c, d int, e, f, g, h float64, i, j string, k, l, m bool, n point, o []int, p error, q any, r uint8)
	} = spreader{-3}
	method := reflect.ValueOf(spreads).Method(0)
	fmt.Println(method.Type(), method.Type().NumOut())
	show(method.Call(arguments[1:]))
	show(reflect.TypeOf(spreads).Method(0).Func.Call([]reflect.Value{reflect.ValueOf(spreads), arguments[1]}))
	made := reflect.MakeFunc(reflect.TypeOf(x), func(arguments []reflect.Value) []reflect.Value {
		results := reflect.ValueOf(spread).Call(arguments)
		results[0] = reflect.ValueOf(800)
		return results
	}).Interface().(func(int, float64) (int, int, int, int, float64, float64, float64, float64, string, string, bool, bool, bool, point, []int, error, any, uint8))
	fmt.Println(made(8, 4.5))
	nothing := reflect.MakeFunc(reflect.TypeOf(func() {}), func([]reflect.Value) []reflect.Value { return nil }).Interface().(func())
	nothing()
	pair := func(n int) (int, error) { return n, fmt.Errorf("%d", n) }
	show(reflect.ValueOf(pair).Call([]reflect.Value{reflect.ValueOf(9)}))
}
