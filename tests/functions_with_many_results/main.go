package main

import (
	"fmt"
	"reflect"
)

type rows struct{ first int }

func (r rows) Eighteen() (int, string, float64, int, string, float64, int, string, float64, int, string, float64, int, string, float64, int, string, float64) {
	return r.first, "s1", 2.5, 3, "s4", 5.5, 6, "s7", 8.5, 9, "s10", 11.5, 12, "s13", 14.5, 15, "s16", 17.5
}

type eighteen interface {
	Eighteen() (int, string, float64, int, string, float64, int, string, float64, int, string, float64, int, string, float64, int, string, float64)
}

func thirteen(a int, b string) (int, string, float64, int, string, float64, int, string, float64, int, string, float64, int) {
	return a, b, 2.5, 3, "s4", 5.5, 6, "s7", 8.5, 9, "s10", 11.5, 12
}

func recovering(crash bool) (r0 int, r1 string, r2 float64, r3 int, r4 string, r5 float64, r6 int, r7 string, r8 float64, r9 int, r10 string, r11 float64, r12 int, r13 string, r14 float64, r15 int, r16 string, r17 float64) {
	defer func() {
		if recovered := recover(); recovered != nil {
			r1 = fmt.Sprint(recovered)
		}
	}()
	r17 = 17
	if crash {
		panic("recovered")
	}
	return 0, "s1", 2.5, 3, "s4", 5.5, 6, "s7", 8.5, 9, "s10", 11.5, 12, "s13", 14.5, 15, "s16", 17.5
}

func show(results []reflect.Value) {
	for _, r := range results {
		fmt.Print(r, " ")
	}
	fmt.Println()
}

func main() {
	f := thirteen
	fmt.Println(f(7, "seven"))
	fmt.Println(reflect.TypeOf(f))
	show(reflect.ValueOf(f).Call([]reflect.Value{reflect.ValueOf(8), reflect.ValueOf("eight")}))

	made := reflect.MakeFunc(reflect.TypeOf(f), func(args []reflect.Value) []reflect.Value {
		results := reflect.ValueOf(f).Call(args)
		results[12] = reflect.ValueOf(-12)
		return results
	}).Interface().(func(int, string) (int, string, float64, int, string, float64, int, string, float64, int, string, float64, int))
	fmt.Println(made(9, "nine"))

	var held eighteen = rows{70}
	fmt.Println(held.Eighteen())
	show(reflect.ValueOf(held).Method(0).Call(nil))
	fmt.Println(reflect.TypeOf(held).Method(0).Type)
	bound := held.Eighteen
	fmt.Println(bound())

	fmt.Println(recovering(false))
	fmt.Println(recovering(true))

	literal := func() (int, string, float64, int, string, float64, int, string, float64, int, string, float64, int, string, float64, int, string, float64, int, string, float64, int, string, float64, int, string, float64, int, string, float64, int, string, float64) {
		return 0, "s1", 2.5, 3, "s4", 5.5, 6, "s7", 8.5, 9, "s10", 11.5, 12, "s13", 14.5, 15, "s16", 17.5, 18, "s19", 20.5, 21, "s22", 23.5, 24, "s25", 26.5, 27, "s28", 29.5, 30, "s31", 32.5
	}
	fmt.Println(literal())
	fmt.Println(reflect.TypeOf(literal).NumOut())
}
