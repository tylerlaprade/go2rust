package main

import "fmt"

type Meter struct{ N int }

var current *Meter

// String reads the meter again through current, which can be the pointer
// being printed.
func (m Meter) String() string { return fmt.Sprintf("meter %d of %d", m.N, current.N) }

// Gauge's String has a pointer receiver, writes through it and reads the
// gauge again through a pointer the gauge holds to itself.
type Gauge struct {
	Level int
	Self  *Gauge
}

func (g *Gauge) String() string {
	g.Level++
	return fmt.Sprintf("gauge %d of %d", g.Level, g.Self.Level)
}

// Fault's Error reads it again through a pointer it holds to itself.
type Fault struct {
	Code int
	Self *Fault
}

func (f *Fault) Error() string { return fmt.Sprintf("fault %d of %d", f.Code, f.Self.Code) }

type Labels []string

// counted reads the labels again through a pointer it captured.
var counted func() int

func (l Labels) String() string { return fmt.Sprintf("%d labels of %d", len(l), counted()) }

type Shower interface{ String() string }

func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done
	m := Meter{4}
	current = &m
	shown := current
	fmt.Println(any(shown))
	fmt.Println(shown)
	fmt.Printf("%v %s\n", shown, shown)
	fmt.Println([]any{shown, &m})
	var s fmt.Stringer = shown
	fmt.Println(s)
	var sh Shower = shown
	fmt.Println(sh)

	gauge := &Gauge{Level: 1}
	gauge.Self = gauge
	fmt.Println(any(gauge))
	fmt.Println(gauge)
	fmt.Println(gauge.Level)

	fault := &Fault{Code: 7}
	fault.Self = fault
	var err error = fault
	fmt.Println(err, any(fault))

	l := Labels{"a", "b"}
	labels := &l
	counted = func() int { return len(*labels) }
	fmt.Println(any(labels))

	var none *Meter
	fmt.Println(any(none) == nil, none == nil)
	fmt.Println(any(none), none)
}
