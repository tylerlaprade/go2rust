package main

import "fmt"

func panicking(yield func() bool) { yield(); panic("after the return") }
func twice(yield func(int) bool)  { _ = yield(0) && yield(1) }

func blank() (_ int, s string) {
	defer func() { fmt.Println("recovered", recover(), s) }()
	for range panicking {
		return 4, "blank"
	}
	return
}

func one() any {
	defer func() { recover() }()
	for i := range twice {
		for range panicking {
			if i == 0 {
				return i + 5
			}
		}
	}
	return "end"
}

func plainReturn(early bool) (int, string) {
	defer func() { recover() }()
	if early {
		return 1, "early"
	}
	for i := range twice {
		if i == 7 {
			return 7, "never"
		}
	}
	panic("before a return")
}

func secondDefer() (int, error) {
	defer func() { recover() }()
	defer func() { panic("deferred") }()
	for range twice {
		return 3, fmt.Errorf("kept")
	}
	return 0, nil
}

func deferInRange() (int, string) {
	for i := range twice {
		defer func() { fmt.Println("deferred", i, recover()) }()
		for range panicking {
			return i + 2, "inner"
		}
	}
	return 0, ""
}

func literal() int {
	defer func() { recover() }()
	f := func() int {
		for range twice {
			return 8
		}
		return 0
	}
	return f()
}

func returnsOnlyInLiterals() int {
	defer func() { recover() }()
	for range panicking {
		f := func() int { return 9 }
		fmt.Println("literal in a body", f())
	}
	return 1
}

func inLiteral() string {
	f := func() (string, int) {
		defer func() { recover() }()
		for range panicking {
			return "literal", 6
		}
		return "", 0
	}
	s, n := f()
	return fmt.Sprint(s, n)
}

func generic[T any](v T) T {
	defer func() { recover() }()
	for range panicking {
		return v
	}
	panic("unreached")
}

func main() {
	fmt.Println(blank())
	fmt.Println(one())
	fmt.Println(plainReturn(true))
	fmt.Println(plainReturn(false))
	fmt.Println(secondDefer())
	fmt.Println(deferInRange())
	fmt.Println(literal())
	fmt.Println(returnsOnlyInLiterals())
	fmt.Println(inLiteral())
	fmt.Println(generic("t"), generic(2.5))
}
