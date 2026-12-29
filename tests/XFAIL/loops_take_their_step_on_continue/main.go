package main

import "fmt"

func count(yield func(int) bool) {
	for i := 0; i < 3; i++ {
		if !yield(i) {
			return
		}
	}
}

func plain() {
	for i := 0; i < 5; i++ { // every number but two
		if i == 2 {
			// not this one
			continue
		}
		fmt.Println("plain", i)
	}
	for i := uint8(250); i > 5; i++ {
		if i == 252 {
			continue
		}
		fmt.Println("wraps", i)
	}
	const step = 3
	for i := 12; i > 0; i -= step {
		if i == 6 {
			continue
		}
		fmt.Println("down", i)
	}
	for x := 0.5; x < 3; x += 0.75 {
		if x == 1.25 {
			continue
		}
		fmt.Println("float", x)
	}
	n := 0
	for ; n < 4; n++ {
		if n%2 == 0 {
			continue
		}
		fmt.Println("outside", n)
	}
	fmt.Println("after", n)
	for i := 0; i < 3; i++ {
		fmt.Println("last", i)
		continue
	}
}

func hidden() {
	for i := 0; i < 4; i++ {
		i := i * 2
		if i == 2 {
			continue
		}
		fmt.Println("body", i)
	}
	for i := 0; i < 4; i++ {
		if i := i + 1; i == 2 {
			continue
		}
		fmt.Println("if", i)
	}
	for i := 0; i < 4; i++ {
		if i == 1 {
			continue
		}
		i := i * 10
		fmt.Println("later", i)
	}
	for i := 0; i < 3; i++ {
		var x any = i
		switch i := x.(type) {
		case int:
			if i == 1 {
				continue
			}
			fmt.Println("type", i)
		}
	}
outer:
	for i := 0; i < 3; i++ {
		for i := 0; i < 3; i++ {
			if i == 1 {
				continue outer
			}
			fmt.Println("inner", i)
		}
	}
}

func shared() {
	var kept []func() int
	for i := 0; i < 4; i++ {
		if i == 1 {
			continue
		}
		kept = append(kept, func() int { i += 10; return i })
	}
	for _, f := range kept {
		fmt.Println("kept", f(), f())
	}
	var p *int
	for i := 0; i < 4; i++ {
		if i == 1 {
			p = &i
			continue
		}
		fmt.Println("address", i)
	}
	fmt.Println("address", *p)
	for i, j := 0, 0; i < 4; i++ {
		if i == 1 {
			continue
		}
		func() { j += i }()
		fmt.Println("beside", i, j)
	}
}

func nested() {
	ch := make(chan int, 1)
rows:
	for i := 0; i < 5; i++ {
		switch i {
		case 0:
			continue
		case 1:
			if len(ch) == 0 {
				break
			}
			fmt.Println("never")
		case 4:
			break rows
		}
		select {
		case ch <- i:
			continue
		default:
			if i == 3 {
				break
			}
			fmt.Println("full", i)
		}
		for j := 0; j < 3; j++ {
			if j == i {
				continue
			}
			if j == 2 {
				continue rows
			}
			fmt.Println("nested", i, j)
		}
		fmt.Println("end", i)
	}
	for i := 0; i < 3; i++ {
		for n := range count {
			if n == i {
				continue
			}
			if n == 2 {
				break
			}
			fmt.Println("function", i, n)
		}
	}
walk:
	for i := 0; i < 3; i++ {
		for n := range count {
			if n == 1 {
				continue walk
			}
			fmt.Println("leaves", i, n)
		}
	}
	for i := 0; i < 4; i++ {
		tries := 0
	again:
		tries++
		if tries < i {
			goto again
		}
		if i == 2 {
			continue
		}
		fmt.Println("tries", i, tries)
	}
}

func main() {
	plain()
	hidden()
	shared()
	nested()
}
