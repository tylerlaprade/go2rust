// In a program with goroutines: slicing a value of a defined string type
// gives a value of that type, as p[:i] does for a Path: it is returned, converted with string(...),
// compared, concatenated, stored in fields, map keys and elements, and
// printed with its type.
package main

import (
	"fmt"
	"sync"
)

type Key string

type Path string

func lastSlash(s string) int {
	for i := len(s) - 1; i >= 0; i-- {
		if s[i] == '/' {
			return i
		}
	}
	return -1
}

func (p Path) Dir() Path {
	i := lastSlash(string(p))
	if i < 0 {
		return "."
	}
	return p[:i]
}

func (p Path) Base() string { return string(p[lastSlash(string(p))+1:]) }

func (k Key) Short() string { return string(k[:3]) }

type Rec struct{ K Key }

func show(k Key, n int) string { return fmt.Sprint(k, n) }

func pair(k Key) (Key, Key) { return k[:1], k[1:] }

type Box struct{ items []Key }

func (b *Box) Add(k Key) { b.items = append(b.items, k) }

func main() {
	k := Key("abcdef")
	s := k[1:4]
	fmt.Printf("%T %v %s\n", s, s, k.Short())
	var x Key = k[1:]
	x2 := k[:1]
	y := k[:2] + k[4:]
	r := Rec{K: k[2:4]}
	m := map[Key]int{k[:3]: 1}
	m[k[:3]]++
	ks := []Key{k[3:], k[:1]}
	ks[0] = k[:0]
	fmt.Println(x, x2, y, r.K, m["abc"], ks, len(ks[0]), len(k[2:]))
	fmt.Println(k[2:3] == "c", k[2:3] < "d", Key("xyz")[1:] == "yz", string(k[:2])+"!")
	fmt.Printf("%v %q %T\n", k[1:2], k[1:2], k[1:2])

	fmt.Println(k[1:4], len(k[1:]), fmt.Sprint(k[2:]))
	fmt.Println(show(k[2:], 1), Path("/a/b")[1:].Base())
	a, b := pair(k)
	ks = append(ks, k[:2], k[4:])
	bx := &Box{}
	bx.Add(k[3:])
	ch := make(chan Key, 1)
	ch <- k[:1]
	byName := map[string]Key{}
	byName["x"] = k[2:4]
	fmt.Println(a, b, ks, bx.items, <-ch, byName)
	switch k[:3] {
	case "abc":
		fmt.Println("matched")
	}
	var boxed any = k[:2]
	fmt.Printf("%v %T\n", boxed, boxed)

	p := Path("/usr/local/bin/go")
	fmt.Println(p.Dir(), p.Dir().Dir(), p.Base(), Path("x").Dir())

	// Goroutines each take their own prefix.
	prefixes := make([]Key, 4)
	var wg sync.WaitGroup
	for i := range prefixes {
		wg.Add(1)
		go func(i int) {
			defer wg.Done()
			prefixes[i] = k[:i+1]
		}(i)
	}
	wg.Wait()
	fmt.Println(prefixes)
}
