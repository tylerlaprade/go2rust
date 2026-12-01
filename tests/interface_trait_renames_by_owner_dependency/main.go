package main

import (
	"fmt"

	"example.com/traitowner/dep"
)

type Display interface{ Paint() string }

type item struct{}

func (item) Show() string   { return "show" }
func (item) Render() string { return "render" }
func (item) Paint() string  { return "paint" }

func main() {
	var d dep.Display_ = item{}
	var o dep.Display = item{}
	var mine Display = item{}
	fmt.Println(dep.Use(d), dep.UseOther(o), mine.Paint())
}
