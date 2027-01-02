// recover stops a panic only when the deferred function calls it itself.
// A deferred func value, method value or interface method names its
// function only when it runs; a helper that calls recover and is called
// from one, not deferred, gets nil, and the panic goes on.
package main

import (
	"errors"
	"fmt"
)

func logPanic(tag string) {
	if r := recover(); r != nil {
		fmt.Println(tag, "recovered", r)
	} else {
		fmt.Println(tag, "nothing to recover")
	}
}

func viaHelper() { logPanic("helper") }

type Closer struct{ name string }

func (c Closer) Close() { logPanic(c.name) }

func (c *Closer) Recover() {
	if r := recover(); r != nil {
		fmt.Println(c.name, "method recovered", r)
	}
}

type closer interface{ Close() }

// catch runs f and reports the panic that reached it.
func catch(name string, f func()) {
	defer func() {
		r := recover()
		fmt.Printf("%s: panic reached catch: %v\n", name, r)
	}()
	f()
}

func main() {
	catch("literal value", func() {
		cleanup := func() { logPanic("literal") }
		defer cleanup()
		panic("boom1")
	})
	catch("named value", func() {
		f := viaHelper
		defer f()
		panic("boom2")
	})
	catch("interface method", func() {
		var c closer = Closer{"iface"}
		defer c.Close()
		panic("boom3")
	})
	catch("method value", func() {
		c := Closer{"mvalue"}
		f := c.Close
		defer f()
		panic("boom4")
	})
	catch("method expression", func() {
		f := Closer.Close
		defer f(Closer{"mexpr"})
		panic(errors.New("boom5"))
	})
	// The same functions deferred so that they are the deferred call
	// themselves recover.
	catch("recovering value", func() {
		f := logPanic
		defer f("value")
		panic("boom6")
	})
	catch("recovering method value", func() {
		c := &Closer{name: "pvalue"}
		f := c.Recover
		defer f()
		panic("boom7")
	})
	catch("recovering literal value", func() {
		f := func() {
			if r := recover(); r != nil {
				fmt.Println("literal recovered", r)
			}
		}
		defer f()
		panic("boom8")
	})
	catch("recovering interface method", func() {
		var r interface{ Recover() } = &Closer{name: "iface2"}
		defer r.Recover()
		panic("boom9")
	})
}
