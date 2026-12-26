package main

import "fmt"

func each(yield func(int) bool) {
	defer fmt.Println("each ends")
	for i := range 3 {
		if !yield(i) {
			return
		}
	}
}

func pairs(yield func(int, string) bool) {
	for i, s := range []string{"a", "b", "c"} {
		if !yield(i, s) {
			fmt.Println("pairs stopped")
			return
		}
	}
}

func retry() {
	tries := 0
again:
	tries++
	for i := range each {
		if i == 1 && tries < 3 {
			goto again
		}
		fmt.Println(tries, i)
	}
}

func forward(stop int) (n int) {
	for i := range each {
		if i == stop {
			goto done
		}
		n += 10
	}
	n++
done:
	n += 100
	return n
}

func result(stop int) int {
	n := 0
loop:
	for i := range each {
		n++
		if n < stop {
			goto loop
		}
		if i == 2 {
			return n
		}
	}
	panic("not reached")
}

func nested(want string) string {
	out := ""
outer:
	for i := range each {
		tried := false
	inner:
		for _, s := range pairs {
			for _, c := range pairs {
				out += c
				switch {
				case len(out) > 14:
					goto end
				case s == "b" && !tried:
					tried = true
					goto inner
				case s == want:
					continue outer
				case c == "b":
					goto next
				}
			}
		next:
			out += "."
		}
		out += fmt.Sprint(i)
	}
	return out + " fell off"
end:
	return out + " end"
}

func inClosure() {
	for i := range each {
		f := func() int {
			k := 0
		top:
			for j := range each {
				k += j + 1
				if k < 6 {
					goto top
				}
			}
			return k
		}
		fmt.Println(i, f())
		if i == 1 {
			goto out
		}
	}
out:
	fmt.Println("out")
}

func deferred() (s string) {
	defer func() { s += fmt.Sprint(" recovered ", recover()) }()
	n := 0
again:
	for i := range each {
		defer func() { s += fmt.Sprint(" d", n, i) }()
		if n < 2 {
			n++
			goto again
		}
	}
	var p *int
	return fmt.Sprint(*p)
}

func inCase(k int) {
	switch k {
	case 1:
		count := 0
	more:
		for i := range each {
			count++
			if count < 4 {
				goto more
			}
			if i == 1 {
				break
			}
			fmt.Println("case", count, i)
		}
		fmt.Println("after", count)
	default:
		fmt.Println("default")
	}
}

func mixed() {
	n := 0
a:
	n++
	for i := range each {
		for j := range 3 {
			if j == 1 {
				if n < 3 {
					goto a
				}
				goto b
			}
			fmt.Println("mixed", n, i, j)
		}
	}
	fmt.Println("skipped")
b:
	fmt.Println("b", n)
}

func main() {
	retry()
	fmt.Println(forward(1), forward(9))
	fmt.Println(result(1), result(4))
	fmt.Println(nested("a"))
	fmt.Println(nested("c"))
	fmt.Println(nested("z"))
	inClosure()
	fmt.Println(deferred())
	inCase(1)
	inCase(2)
	mixed()
}
