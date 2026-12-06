// fmt calls a String method only when it is fmt.Stringer's String() string:
// a String that returns a defined string type is an ordinary method, and
// the value prints as its fields.
package main

import "fmt"

type Label string

type Tag struct{ S string }

func (t Tag) String() Label { return Label("tag" + t.S) }

type Code int

func (c Code) String() Label { return Label(fmt.Sprintf("code-%d", int(c))) }

type Real struct{ N int }

func (r Real) String() string { return fmt.Sprintf("real-%d", r.N) }

type Ptr struct{ V int }

func (p *Ptr) String() Label { return "ptr" }

func main() {
	t := Tag{"x"}
	fmt.Println(t, &t, any(t))
	fmt.Printf("%v %s %+v\n", t, t, t)
	fmt.Println(t.String(), string(t.String()))
	c := Code(7)
	fmt.Println(c, c.String())
	fmt.Printf("%v %d\n", c, c)
	fmt.Println([]Tag{{"a"}, {"b"}}, map[string]Code{"k": 3})
	fmt.Println(Real{5}, []Real{{1}})
	p := &Ptr{2}
	fmt.Printf("%v %+v\n", *p, *p)
	fmt.Println(p.String())
}
