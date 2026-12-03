package main

import "fmt"

// A pointer method called on a package-level pointer runs with the
// pointee free: a hook the method calls reads the struct again through the
// global, as one a local pointer's method calls does through the local.
type Set struct {
	name  string
	count int
	hook  func()
}

var Current = &Set{name: "cur"}

func (s *Set) Bump() {
	s.count++
	if s.hook != nil {
		s.hook()
	}
}

func (s *Set) Report() string { return fmt.Sprint(s.name, "=", s.count) }

func report() { fmt.Println("report:", Current.Report()) }

// The same program with a goroutine, so every value is behind a lock.
func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done

	Current.hook = report
	Current.Bump()
	local := &Set{name: "local"}
	local.hook = func() { fmt.Println("local hook", local.Report()) }
	local.Bump()
	fmt.Println(Current.count, local.count)
}
