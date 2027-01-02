package main

func run_defers_other(f func()) { f() }

func recovers(name string, f func()) {
	defer func() {
		recover()
		show(name + " after a panic")
	}()
	f()
}
