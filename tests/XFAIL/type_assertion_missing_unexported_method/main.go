package main

import "fmt"

type hidden interface{ secret() int }
type Public interface{ Shown() string }

type T struct{}

func (T) Shown() string { return "shown" }

func main() {
	for _, f := range []func(){
		func() { var x any = 5; _ = x.(hidden) },
		func() { var x any = T{}; _ = x.(hidden) },
		func() { var x any = 5; _ = x.(Public) },
		func() { var x any; _ = x.(Public) },
	} {
		func() {
			defer func() { fmt.Println(recover()) }()
			f()
		}()
	}
}
