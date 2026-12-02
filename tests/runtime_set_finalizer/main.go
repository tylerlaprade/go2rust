package main

import (
	"fmt"
	"runtime"
)

// Go does not promise that a finalizer runs, so a program may set one and
// clear it and go on; this one never relies on it running.

type Resource struct{ id int }

func main() {
	r := &Resource{id: 7}
	runtime.SetFinalizer(r, func(r *Resource) {})
	runtime.GC()
	runtime.KeepAlive(r)
	fmt.Println("resource", r.id)
	runtime.SetFinalizer(r, nil)
	fmt.Println("cleared")
}
