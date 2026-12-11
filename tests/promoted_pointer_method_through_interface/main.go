package main

import "fmt"

// A pointer method promoted from an embedded struct, called through an
// interface, changes the outer value, not a copy of the embedded one.

type counter struct {
	n int
}

func (c *counter) Inc() { c.n++ }

type named struct {
	counter
	name string
}

type deep struct {
	*named
	extra int
}

type incer interface{ Inc() }

func main() {
	v := &named{name: "a"}
	var i incer = v
	i.Inc()
	i.Inc()
	fmt.Println(v.n)
	d := deep{named: &named{name: "b"}}
	var j incer = d
	j.Inc()
	fmt.Println(d.n)
	var k incer = &d
	k.Inc()
	fmt.Println(d.n)
}
