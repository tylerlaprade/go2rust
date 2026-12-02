package main

import "fmt"

type Runner interface{ Run() int }

type F func() int

func (f F) Run() int { return f() }

// Box returns its receiver, a copy of the function value made at the call.
func (f F) Box() Runner { return f }

func (f F) BoxParen() Runner { return (f) }

func main() {
	f := F(func() int { return 4 })
	r := f.Box()
	p := f.BoxParen()
	f = func() int { return 7 }
	fmt.Println(r.Run(), p.Run(), f.Run())
}
