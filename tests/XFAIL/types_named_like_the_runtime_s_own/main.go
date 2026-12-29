package main

import (
	"fmt"
	"strings"

	"example.com/named/kit"
)

const usage = `usage: named [flags]

	-v	say "more"
	-q	say r"less"# and \n is two characters
`

const hidden = `a tab	and
a zero​width space`

func Map[T, U any](s []T, f func(T) U) []U {
	out := make([]U, 0, len(s))
	for _, x := range s {
		out = append(out, f(x))
	}
	return out
}

func Func(n int) int { return n * 2 }

const Slice = "a constant"

type step func(int) (int, step)

func first(n int) (int, step) { return n + 1, second }

func second(n int) (int, step) {
	if n > 5 {
		return n, nil
	}
	return n * 2, first
}

func local(n int) int {
	type Map struct{ n int }
	m := map[string]Map{"a": {n}}
	return m["a"].n
}

func generic[Map comparable, Func any](m map[Map]Func, k Map) (Func, bool) {
	v, ok := m[k]
	return v, ok
}

func size(n int) (word string, err error) {
	switch {
	case n < 0:
		return "", fmt.Errorf("negative: %d", n)
	case n < 10:
		return "small", nil
	default:
		word = "large"
		return
	}
}

func kind(x any) string {
	switch x := x.(type) {
	case int:
		return fmt.Sprint("int ", x)
	case string:
		if x == "" {
			return "empty"
		} else {
			return x
		}
	}
	return "other"
}

func digit(n int) string {
	return [...]string{0: "zero", 2: "two"}[n]
}

func spelled(n int) string {
	switch n {
	case 1:
		return [...]string{1: "one"}[n]
	default:
		return digit(n)
	}
}

func late(n int) (out int) {
	defer func() { out++ }()
	if n > 0 {
		return n
	}
	return -n
}

func ready(ch chan int) int {
	select {
	case v := <-ch:
		return v
	default:
		return -1
	}
}

func bounds(s []int, a, b int) (out string) {
	defer func() { out = fmt.Sprint(recover()) }()
	return fmt.Sprint(s[a:b])
}

func main() {
	fmt.Print(usage)
	fmt.Println(len(usage), len(hidden), strings.Count(hidden, "\n"))
	fmt.Println(Map([]int{1, 2, 3}, Func), Slice)
	fmt.Println(Map([]string{"a", "b"}, strings.ToUpper))
	for n, s := 1, step(first); s != nil; {
		n, s = s(n)
		fmt.Println("step", n)
	}
	m := kit.Map{Of: map[string]kit.Slice{"x": {1, 2}}}
	var f kit.Func = func(s kit.Slice) kit.Map { return kit.Map{Of: map[string]kit.Slice{"s": s}} }
	fmt.Println(m, m.Len(), f(m.Of["x"][1:]), kit.Sum(m.Of["x"]))
	fmt.Println(local(3))
	fmt.Println(generic(map[int]string{1: "one"}, 1))
	fmt.Println(size(-1))
	fmt.Println(size(1))
	fmt.Println(size(100))
	fmt.Println(kind(1), kind(""), kind("text"), kind(1.5))
	fmt.Println(spelled(0), spelled(1), spelled(2), (len(`(
") `)+1)*2)
	fmt.Println(late(2), late(-2))
	ch := make(chan int, 1)
	fmt.Println(ready(ch))
	ch <- 7
	fmt.Println(ready(ch))
	s := []int{1, 2, 3}
	var array [4]int
	copy(array[1:], s)
	word := "héllo"
	fmt.Println(s[:2], s[1:], s[:], s[1:2:3], array[:3], (&array)[2:], word[1:3], word[3:])
	low := uint8(1)
	fmt.Println(s[low:], word[low:])
	fmt.Println(bounds(s, 2, 1), bounds(s, -1, 1), bounds(s, 0, 9))
}
