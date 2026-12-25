package main

func through_method[T any](f func() T) T {
	v := f()
	return v
}

func plainly(f func()) { through_method_plain(f) }

func through_method_plain(f func()) { f() }

type runner struct{ name string }

func (r runner) through_method(f func()) { f() }

func run_defers(f func()) { f() }

func run_defers_panicking[T any](f func(), v T) T {
	f()
	return v
}

func run_defers_exiting(f func()) { f() }

func run_defers_at_return(f func()) {
	defer f()
}
