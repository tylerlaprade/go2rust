// panic(nil), with a literal nil or a nil interface, panics with a
// *runtime.PanicNilError, a runtime error, as Go does since 1.21.
package main

import (
	"fmt"
	"runtime"
)

func catch(f func()) {
	defer func() {
		r := recover()
		_, isRuntime := r.(runtime.Error)
		err, isError := r.(error)
		msg := ""
		if isError {
			msg = err.Error()
		}
		fmt.Printf("%T %v %v %q\n", r, r == nil, isRuntime, msg)
	}()
	f()
}

func main() {
	catch(func() { panic(nil) })
	var v any
	catch(func() { panic(v) })
	var e error
	catch(func() { panic(e) })
	catch(func() { panic("not nil") })
}
