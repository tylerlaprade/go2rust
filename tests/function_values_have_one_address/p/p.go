package p

import "reflect"

func Plain() {}

func Gen[E any](e E) E { return e }

var F = Plain

func At(f any) uintptr { return reflect.ValueOf(f).Pointer() }

func Codes() []uintptr { return []uintptr{At(Plain), At(Gen[int])} }

func Literal() func() { return func() { println("x") } }
