// runtime.Error is the interface of the errors the runtime panics with. A
// recovered runtime panic asserts to it, matches its type switch case and is
// found by errors.As; an error the program raised does not, unless its type
// has a RuntimeError method. A runtime.Error is still an error: it prints,
// wraps with %w and unwraps.
package main

import (
	"errors"
	"fmt"
	"runtime"
	"sync"
)

type BadInput struct{ N int }

func (b BadInput) Error() string { return fmt.Sprintf("bad input %d", b.N) }

// Fault is the program's own runtime.Error.
type Fault struct{ Op string }

func (f *Fault) Error() string { return "fault in " + f.Op }
func (f *Fault) RuntimeError() {}

func classify(r any) string {
	switch v := r.(type) {
	case nil:
		return "nothing"
	case runtime.Error:
		return "runtime error: " + v.Error()
	case error:
		return "error: " + v.Error()
	default:
		return fmt.Sprint("value: ", v)
	}
}

func run(f func()) (desc string, isRuntime bool, err error) {
	defer func() {
		r := recover()
		desc = classify(r)
		_, isRuntime = r.(runtime.Error)
		if re, ok := r.(runtime.Error); ok {
			re.RuntimeError()
			err = fmt.Errorf("caught: %w", re)
		} else if e, ok := r.(error); ok {
			err = e
		}
	}()
	f()
	return "no panic", false, nil
}

func mustRuntime(r any) runtime.Error {
	return r.(runtime.Error)
}

func check(err error) runtime.Error {
	if re, ok := err.(runtime.Error); ok {
		return re
	}
	return nil
}

func main() {
	var m map[string]int
	var p *BadInput
	xs := []int{1, 2, 3}
	idx := 5
	zero := 0
	cases := []func(){
		func() {},
		func() { _ = 10 / zero },
		func() { _ = xs[idx] },
		func() { m["a"] = 1 },
		func() { _ = p.N },
		func() { panic(BadInput{7}) },
		func() { panic(errors.New("plain")) },
		func() { panic("text") },
		func() { var a any = "s"; _ = a.(int) },
		func() { panic(&Fault{"disk"}) },
	}
	for i, c := range cases {
		desc, isRT, err := run(c)
		fmt.Printf("%d: %s | %v | %v\n", i, desc, isRT, err)
		var re runtime.Error
		fmt.Println("  as:", errors.As(err, &re), re != nil)
		if re != nil {
			fmt.Println("  found:", re, check(re) != nil)
		}
		if err != nil {
			_, ok := err.(runtime.Error)
			fmt.Println("  direct:", ok, check(err) == nil, errors.Unwrap(err) != nil)
		}
	}
	var fault error = &Fault{"net"}
	fmt.Println("fault:", check(fault))

	// Workers recover their own panics; each reports whether its panic was
	// a runtime.Error.
	var wg sync.WaitGroup
	results := make([]bool, 3)
	for i := range 3 {
		wg.Add(1)
		go func() {
			defer wg.Done()
			_, results[i], _ = run(cases[i])
		}()
	}
	wg.Wait()
	fmt.Println("workers:", results)

	defer func() {
		r := recover()
		re := mustRuntime(r)
		fmt.Println("must:", re)
		defer func() {
			fmt.Println("second:", recover() != nil)
		}()
		mustRuntime("not an error")
	}()
	_ = xs[idx+zero]
}
