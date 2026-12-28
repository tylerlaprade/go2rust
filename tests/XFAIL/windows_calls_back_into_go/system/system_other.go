//go:build !windows

package system

import (
	"reflect"
	"unsafe"
)

func Call(f any, words ...uintptr) uintptr {
	function := reflect.ValueOf(f)
	if function.IsNil() {
		return f.(func() uintptr)()
	}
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
	word, _ := firstInteger(function.Call(arguments)[0])
	return word
}

func firstInteger(v reflect.Value) (uintptr, bool) {
	switch {
	case v.CanInt():
		return uintptr(v.Int()), true
	case v.CanUint():
		return uintptr(v.Uint()), true
	case v.CanFloat():
		return 0, false
	case v.Kind() == reflect.Array:
		return firstInteger(v.Index(0))
	case v.Kind() == reflect.Struct:
		for i := range v.NumField() {
			if word, ok := firstInteger(v.Field(i)); ok {
				return word, true
			}
		}
		return 0, false
	default:
		return v.Pointer(), true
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
