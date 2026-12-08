// A value a dependency panics with is the value recover gives back here:
// an int is an int and a struct is the struct, not their text, as for a
// panic of this package.
package main

import (
	"errors"
	"fmt"
	"sync"

	"example.com/panicacrossg/dep"
)

func catch(f func()) (desc string) {
	defer func() {
		switch v := recover().(type) {
		case nil:
			desc = "no panic"
		case int:
			desc = fmt.Sprintf("int %d", v)
		case string:
			desc = "string " + v
		case dep.Code:
			desc = fmt.Sprintf("code %d %s", v.N, v.Note)
		case *dep.Code:
			v.N++
			desc = fmt.Sprintf("pointer %d %s", v.N, v.Note)
		case error:
			desc = fmt.Sprintf("error %v %v", v, errors.Is(v, dep.ErrBad))
		default:
			desc = fmt.Sprintf("other %T %v", v, v)
		}
	}()
	f()
	return
}

func main() {
	fmt.Println(catch(func() { dep.Fail(7) }))
	fmt.Println(catch(func() { dep.Fail("text") }))
	fmt.Println(catch(func() { dep.Fail(2.5) }))
	fmt.Println(catch(func() { dep.Fail([]int{1, 2}) }))
	fmt.Println(catch(func() { dep.FailCode(3) }))
	fmt.Println(catch(func() { dep.FailPtr(4) }))
	fmt.Println(catch(func() { dep.FailErr(5) }))
	fmt.Println(catch(func() { dep.FailInt(21) }))
	fmt.Println(catch(func() {}))

	// Workers recover what the dependency panics with in their own
	// goroutines.
	got := make([]string, 3)
	var wg sync.WaitGroup
	for i := range got {
		wg.Add(1)
		go func() {
			defer wg.Done()
			got[i] = catch(func() { dep.FailCode(i * 10) })
		}()
	}
	wg.Wait()
	fmt.Println(got)
}
