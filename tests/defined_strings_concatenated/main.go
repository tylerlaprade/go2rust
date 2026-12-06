// n + "!" of a defined string type is a value of that type wherever it goes.
package main

import (
	"fmt"
	"strings"
)

type Name string

func greet(n Name) Name { return n + "!" }

func (n Name) Twice() Name { return n + n }

type Pair struct{ A, B Name }

func main() {
	out := make([]Name, 2)
	a := Name("x")
	for i := range out {
		out[i] = a + Name("y")
	}
	var r Name = a + "z"
	r2 := a + r
	p := Pair{A: a + "1", B: r + r2}
	m := map[string]Name{"k": a + "m"}
	m["j"] = r + "j"
	ch := make(chan Name, 1)
	ch <- a + "c"
	fmt.Println(out, r, r2, greet(a+"g"), p, m, <-ch, len(a+r))
	if a+"z" == r {
		fmt.Println("equal", (a + "w").Twice(), strings.ToUpper(string(a+"q")))
	}
	switch a + "y" {
	case "xy":
		fmt.Println("switch ok", a+"y" < r, r2+"."+a+"!")
	}
	names := []Name{a + "1", "b" + a}
	names = append(names, a+"3")
	fmt.Printf("%v %q %s\n", names, a+"4", a+"5")
}
