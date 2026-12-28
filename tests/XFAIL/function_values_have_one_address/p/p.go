package p

import "reflect"

type T struct{ n int }

func (t T) Get() int   { return t.n }
func (t *T) Set(n int) { t.n = n }

func Plain() {}

func Gen[E any](e E) E { return e }

var F = Plain

func At(f any) uintptr { return reflect.ValueOf(f).Pointer() }

func Codes(t *T) []uintptr {
	return []uintptr{At(Plain), At(Gen[int]), At(T.Get), At((*T).Set), At(t.Get), At(t.Set)}
}

func Literal() func() { return func() { println("x") } }
