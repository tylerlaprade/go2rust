package dotted

import "runtime"

type T struct{}

func (T) Get() string { return where() }

func Plain() string { return where() }

//go:noinline
func Closure() func() string { return func() string { return where() } }

func where() string {
	pc, _, _, _ := runtime.Caller(1)
	return runtime.FuncForPC(pc).Name()
}
