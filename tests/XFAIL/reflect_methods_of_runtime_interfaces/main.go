// reflect lists the methods of the runtime's own interface types, error,
// runtime.Error and sync.Locker, as it lists those of translated ones.
package main

import (
	"fmt"
	"io"
	"reflect"
	"runtime"
	"sync"
)

func show(t reflect.Type) {
	fmt.Print(t, " ", t.Kind(), " ", t.NumMethod(), ":")
	for i := 0; i < t.NumMethod(); i++ {
		m := t.Method(i)
		fmt.Print(" ", m.Name, " ", m.Type)
	}
	fmt.Println()
}

func main() {
	show(reflect.TypeOf((*error)(nil)).Elem())
	show(reflect.TypeOf((*fmt.Stringer)(nil)).Elem())
	show(reflect.TypeOf((*io.ReadWriter)(nil)).Elem())
	show(reflect.TypeOf((*sync.Locker)(nil)).Elem())
	show(reflect.TypeOf((*runtime.Error)(nil)).Elem())
	m, ok := reflect.TypeOf((*error)(nil)).Elem().MethodByName("Error")
	fmt.Println(m.Name, ok, m.Index)
	var e error = fmt.Errorf("x")
	fmt.Println(reflect.TypeOf(e).Implements(reflect.TypeOf((*error)(nil)).Elem()))
	var mu sync.Mutex
	fmt.Println(reflect.TypeOf(&mu).Implements(reflect.TypeOf((*sync.Locker)(nil)).Elem()))
}
