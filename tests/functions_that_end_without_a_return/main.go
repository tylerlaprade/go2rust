package main

import (
	"errors"
	"fmt"
)

func forever(n int) int {
	for {
		if n%7 == 0 {
			return n
		}
		n++
	}
}

func counted(limit int) (n int, err error) {
	for n = 0; ; n++ {
		if n*n > limit {
			return
		}
		if n > 9 {
			return n, errors.New("too far")
		}
	}
}

func outer(rows [][]int) string {
search:
	for i := 0; ; i++ {
		for _, v := range rows[i] {
			if v < 0 {
				continue search
			}
			if v == 0 {
				break
			}
		}
		return fmt.Sprint("row ", i)
	}
}

func branches(n int) string {
	if n > 100 {
		return "large"
	} else if half := n / 2; half > 10 {
		return fmt.Sprint("half is ", half)
	} else {
		{
			return "small"
		}
	}
}

func kinds(v any) string {
	switch v := v.(type) {
	default:
		return fmt.Sprintf("%T", v)
	case int:
		if v > 0 {
			return "positive"
		} else {
			panic("not positive")
		}
	case nil:
		return "nothing"
	}
}

func matched(c byte) (kind string) {
	switch c {
	case '+', '-':
		return "sign"
	case '0':
		kind = "zero"
		return
	default:
		for {
			if c < 'a' {
				return "other"
			}
			c -= 'a' - 'A'
		}
	}
}

func tagless(n int) int {
	switch {
	case n < 0:
		return -1
	case n == 0:
		panic(errors.New("zero"))
	default:
		return 1
	}
}

func falls(n int) string {
	s := ""
	switch n {
	case 1:
		s += "one "
		fallthrough
	case 2:
		return s + "two"
	default:
		return "many"
	}
}

func received(in, quit chan int) string {
	select {
	case v, ok := <-in:
		if !ok {
			return "closed"
		}
		return fmt.Sprint("got ", v)
	case <-quit:
		return "quit"
	}
}

func jumps(n int) int {
again:
	n--
	if n > 3 {
		goto again
	} else {
		return n
	}
}

func jumpsLast(n int) int {
again:
	n--
	if n < 3 {
		return n
	}
	goto again
}

func deferred(n int) (result int) {
	defer func() {
		if r := recover(); r != nil {
			result = -100
		}
	}()
	for {
		n--
		if n == 5 {
			return n
		}
		if n < 0 {
			panic("below")
		}
	}
}

func pick[T any](items []T, want func(T) bool) (T, bool) {
	for i := 0; ; i++ {
		if i == len(items) {
			var none T
			return none, false
		} else if want(items[i]) {
			return items[i], true
		}
	}
}

func blocks() string {
	defer fmt.Println("leaving")
	select {}
}

func caught(f func() string) (s string) {
	defer func() {
		if r := recover(); r != nil {
			s = fmt.Sprint("caught ", r)
		}
	}()
	return f()
}

func main() {
	fmt.Println(forever(50))
	fmt.Println(counted(20))
	fmt.Println(counted(1000))
	fmt.Println(outer([][]int{{1, -1}, {2, 0, -5}, {3}}))
	fmt.Println(branches(500), branches(50), branches(5))
	fmt.Println(kinds(1), kinds(nil), kinds("x"), caught(func() string { return kinds(-1) }))
	fmt.Println(matched('+'), matched('0'), matched('z'))
	fmt.Println(tagless(-5), tagless(5), caught(func() string { return fmt.Sprint(tagless(0)) }))
	fmt.Println(falls(1), falls(2), falls(3))
	in, quit := make(chan int, 1), make(chan int, 1)
	in <- 4
	fmt.Println(received(in, quit))
	quit <- 1
	fmt.Println(received(in, quit))
	close(in)
	fmt.Println(received(in, quit))
	fmt.Println(jumps(9), jumpsLast(9))
	fmt.Println(deferred(9), deferred(3))
	fmt.Println(pick([]string{"a", "bb", "c"}, func(s string) bool { return len(s) > 1 }))
	fmt.Println(pick([]int{1, 2}, func(n int) bool { return n > 5 }))
	loop := func(n int) int {
		for {
			if n *= 2; n > 50 {
				return n
			}
		}
	}
	fmt.Println(loop(3))
	if len(rowsOf()) > 5 {
		blocks()
	}
}

func rowsOf() []int { return nil }
