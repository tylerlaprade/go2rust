// Method values passed to a method's variadic parameter of a defined func
// type, s.Use(s.add, s.mul) with "type H func(int) int": each is the
// method bound to its receiver.
package main

import "fmt"

type H func(int) int

type Middleware func(H) H

type S struct {
	k   int
	hs  []H
	mws []Middleware
}

func (s *S) add(x int) int { return x + s.k }
func (s S) mul(x int) int  { return x * s.k }

func (s *S) double(next H) H {
	return func(x int) int { return next(x) * 2 }
}

func (s *S) Use(hs ...H)            { s.hs = append(s.hs, hs...) }
func (s *S) Wrap(mws ...Middleware) { s.mws = append(s.mws, mws...) }
func (s *S) Run(x int) (out []int) {
	for _, h := range s.hs {
		wrapped := h
		for i := len(s.mws) - 1; i >= 0; i-- {
			wrapped = s.mws[i](wrapped)
		}
		out = append(out, wrapped(x))
	}
	return out
}

func neg(x int) int { return -x }

func main() {
	s := &S{k: 3}
	s.Use(s.add, s.mul, neg, func(x int) int { return x + 100 })
	fmt.Println(s.Run(2))
	s.Wrap(s.double)
	fmt.Println(s.Run(2))
	s.k = 10
	fmt.Println(s.Run(1))
	t := S{k: 5}
	t.Use(t.mul, s.mul)
	fmt.Println(t.Run(2))
}
