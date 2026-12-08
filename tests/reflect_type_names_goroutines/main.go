// reflect.TypeOf(x).String() names types as reflect does: a func type's
// parameters and results without their names, byte as uint8, so two func
// types that differ only in those names are one type.
package main

import (
	"fmt"
	"reflect"
	"sync"
)

type Point struct{ X, Y int }

func main() {
	it := func(fn func(int) bool, names ...string) (count int, err error) { return 0, nil }
	var b byte = 1
	m := map[string][]Point{}
	bs := []byte("x")
	fmt.Println(reflect.TypeOf(it).String())
	fmt.Println(reflect.TypeOf(b).String(), reflect.TypeOf(m).String(), reflect.TypeOf(bs).String())
	fmt.Println(reflect.TypeOf(it) == reflect.TypeOf(func(func(int) bool, ...string) (int, error) { return 0, nil }))

	var wg sync.WaitGroup
	names := make([]string, 2)
	wg.Add(1)
	go func() {
		defer wg.Done()
		names[0] = reflect.TypeOf(it).String()
		names[1] = reflect.TypeOf(bs).String()
	}()
	wg.Wait()
	fmt.Println(names)
}
