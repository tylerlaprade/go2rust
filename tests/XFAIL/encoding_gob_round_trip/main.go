package main

import (
	"bytes"
	"encoding/gob"
	"fmt"
)

type Shape interface{ Area() float64 }
type Rect struct{ W, H float64 }

func (r Rect) Area() float64 { return r.W * r.H }

type Doc struct {
	Title  string
	Counts map[string]int
	Tags   []string
	Shape  Shape
	ptr    int
}

func main() {
	gob.Register(Rect{})
	var buf bytes.Buffer
	in := Doc{"hello", map[string]int{"a": 1}, []string{"x", "y"}, Rect{2, 3}, 9}
	if err := gob.NewEncoder(&buf).Encode(in); err != nil {
		panic(err)
	}
	var out Doc
	if err := gob.NewDecoder(&buf).Decode(&out); err != nil {
		panic(err)
	}
	fmt.Printf("%+v %v\n", out, out.Shape.Area())
}
