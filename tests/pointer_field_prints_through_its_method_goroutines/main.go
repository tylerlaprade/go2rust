package main

import "fmt"

type Meter struct{ N int }

func (m Meter) String() string { return fmt.Sprintf("meter %d", m.N) }

// Gauge's String has a pointer receiver.
type Gauge struct{ L int }

func (g *Gauge) String() string { return fmt.Sprintf("gauge %d", g.L) }

type Fault struct{ Code int }

func (f *Fault) Error() string { return fmt.Sprintf("fault %d", f.Code) }

type plain struct{ X int }

type Node struct {
	Name  string
	Next  *Meter
	Level *Gauge
	Err   *Fault
	Raw   *plain
}

// Panel holds pointers to Gauges in a map, a slice and an array.
type Panel struct {
	ByName map[string]*Gauge
	List   []*Gauge
	Pair   [2]*Gauge
}

// A struct field holding a pointer whose method set has String or Error
// prints through the method, as fmt calls it for a field too (#551).
func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done
	m := &Meter{4}
	head := &Node{Name: "head", Next: m, Level: &Gauge{2}, Err: &Fault{7}}
	fmt.Println(head)
	fmt.Println(*head)
	fmt.Println(any(head))
	fmt.Printf("%+v\n", *head)
	var none Node
	fmt.Println(none)
	fmt.Println([]Node{{Name: "n", Level: &Gauge{3}}})
	head.Raw = &plain{1}
	fmt.Println(head.Raw != nil)
	panel := Panel{ByName: map[string]*Gauge{"a": {5}}, List: []*Gauge{{6}, nil}, Pair: [2]*Gauge{{8}}}
	fmt.Println(panel)
	fmt.Printf("%+v\n", panel)
}
