// runtime.FuncForPC of a function value's code, as reflect's
// Value.Pointer gives it, is the function the value calls: its name as
// gc names it, and where it begins. Programs name their handlers so.
package main

import (
	"fmt"
	"path/filepath"
	"reflect"
	"runtime"
	"sort"
	"strings"
)

func double(n int) int { return 2 * n }

func square(n int) int {
	return apply([]int{n}, double)[0] * n / 2
}

func apply[T any](xs []T, f func(T) T) []T {
	out := make([]T, len(xs))
	for i, x := range xs {
		out[i] = f(x)
	}
	return out
}

func name(f any) string {
	return runtime.FuncForPC(reflect.ValueOf(f).Pointer()).Name()
}

func main() {
	fmt.Println(name(double))
	fmt.Println(name(square))
	fmt.Println(name(strings.ToUpper))
	fmt.Println(name(apply[int]))
	fmt.Println(name(main))

	handlers := map[string]func(int) int{"double": double, "square": square}
	var keys []string
	for k := range handlers {
		keys = append(keys, k)
	}
	sort.Strings(keys)
	for _, k := range keys {
		fmt.Println(k, "is", name(handlers[k]), apply([]int{1, 2, 3}, handlers[k]))
	}

	f := runtime.FuncForPC(reflect.ValueOf(square).Pointer())
	file, line := f.FileLine(f.Entry())
	fmt.Println(filepath.Base(file), line)
}
