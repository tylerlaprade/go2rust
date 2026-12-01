// A variable, constant or parameter named nil shadows the predeclared nil,
// and the program uses it as the value it holds, while nil elsewhere is
// still nil (#457).
package main

import "fmt"

var nilCount int

// kind names its type switch's variable nil.
func kind(x any) string {
	switch nil := x.(type) {
	case int:
		return fmt.Sprint("int ", nil+1)
	default:
		return fmt.Sprint("other ", nil)
	}
}

// pair has a variable named as go2rust would name nil.
func pair() (int, int) {
	__go_shadowed_nil := 1
	nil := 2
	return __go_shadowed_nil, nil
}

func describe(p *int) string {
	if p == nil {
		return "nil pointer"
	}
	return fmt.Sprint(*p)
}

func main() {
	nil := 42
	fmt.Println(nil, nil+1)
	nil++
	fmt.Println(nil, describe(&nil))
	{
		const nil = "const"
		fmt.Println(nil)
	}
	var p *int
	fmt.Println(describe(p))
	f := func(nil int) int { return nil * 2 }
	fmt.Println(f(4))
	xs := []string{"a"}
	for nil, s := range xs {
		fmt.Println(nil, s)
	}
	nilCount++
	fmt.Println(nilCount)
	fmt.Println(pair())
	fmt.Println(kind(4), kind("s"))
}
