package main

import "fmt"

type guard struct{ name string }

func (g guard) stop() {
	if r := recover(); r != nil {
		fmt.Println(g.name, "stopped", r)
	}
}

// helper calls recover but is never itself the deferred call.
func helper() any { return recover() }

func viaHelper() (out string) {
	defer func() {
		out = fmt.Sprint("helper saw ", helper(), ", direct saw ", recover())
	}()
	panic("one")
}

func notDirect() {
	defer func() {
		func() {
			// A function literal called by the deferred one: too deep.
			fmt.Println("nested literal saw", recover())
		}()
		fmt.Println("deferred literal saw", recover())
	}()
	panic("two")
}

func methodDeferred() {
	defer guard{"method"}.stop()
	panic("three")
}

func funcValueDeferred() {
	f := func() { fmt.Println("func value saw", recover()) }
	defer f()
	panic("four")
}

// deferRecoverOnReturn: a deferred recover() run as the deferred literal
// returns normally recovers for that literal.
func deferRecoverOnReturn() {
	defer func() {
		fmt.Println("after: nothing left to recover:", recover())
	}()
	defer func() {
		defer recover()
	}()
	panic("five")
}

// deferRecoverDuringPanic: run by a panic unwinding the literal, it
// recovers nothing; the next deferred call does.
func deferRecoverDuringPanic() {
	defer func() { fmt.Println("outer recovered", recover()) }()
	defer func() {
		defer recover()
		panic("six")
	}()
}

func normalReturnDefer() {
	defer func() { fmt.Println("no panic, recover gives", recover()) }()
}

func callsFunctionWithDeferredRecover() {
	defer func() { fmt.Println("outer still sees", recover()) }()
	defer func() {
		// inner returns normally: its deferred call is not run by the
		// panic, so its recover sees nothing.
		inner := func() {
			defer func() { fmt.Println("inner deferred saw", recover()) }()
		}
		inner()
	}()
	panic("seven")
}

func main() {
	fmt.Println(viaHelper())
	notDirect()
	methodDeferred()
	funcValueDeferred()
	deferRecoverOnReturn()
	deferRecoverDuringPanic()
	normalReturnDefer()
	callsFunctionWithDeferredRecover()
}
