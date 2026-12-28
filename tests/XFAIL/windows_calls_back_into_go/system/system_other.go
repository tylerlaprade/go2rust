//go:build !windows

package system

import (
	"reflect"
	"unsafe"
)

func Call(f any, words ...uintptr) uintptr {
	function := reflect.ValueOf(f)
	arguments := make([]reflect.Value, function.Type().NumIn())
	for i := range arguments {
		t := function.Type().In(i)
		if t.Size() == 0 {
			arguments[i] = reflect.Zero(t)
			continue
		}
		arguments[i] = reflect.NewAt(t, unsafe.Pointer(&words[0])).Elem()
		words = words[1:]
	}
	result := function.Call(arguments)[0]
	switch {
	case result.CanInt():
		return uintptr(result.Int())
	case result.CanUint():
		return uintptr(result.Uint())
	default:
		return result.Pointer()
	}
}

func Refusal(_ any, why string) string { return why }

func Run(f func()) { f() }

func ThreadID() uintptr { return 0 }

func OnAThread(f func(uintptr) uintptr, n uintptr) uintptr {
	result := make(chan uintptr)
	go func() { result <- f(n) }()
	return <-result
}
