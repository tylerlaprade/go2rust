package main

import (
	"fmt"

	"example/aliases"
	"example/files"
	"example/hidden"
	"example/pointers"
	"example/receivers"
)

type named interface{ Name() string }

func main() {
	f := struct{ files.Outer }{}
	var n named = f
	fmt.Println("a method one system adds:", n.Name() == f.Name(), n.Name() == f.Outer.Name())
	n = &f
	fmt.Println("through a pointer:", n.Name() == f.Name(), n.Name() == f.Outer.Name())

	r := struct{ *receivers.Account }{&receivers.Account{Owner: "Alice"}}
	n = r
	fmt.Println("a receiver that differs:", n.Name(), n.Name() == r.Name())
	n = &r
	fmt.Println("through a pointer:", n.Name(), n.Name() == r.Account.Name())

	h := struct{ hidden.Outer }{hidden.New("Bob")}
	n = h
	fmt.Println("a method one system promotes:", n.Name(), n.Name() == h.Name())
	n = &h
	fmt.Println("through a pointer:", n.Name(), n.Name() == h.Outer.Name())

	p := struct{ pointers.Outer }{pointers.New("Carol")}
	n = p
	fmt.Println("a field that is a pointer on one system:", n.Name(), n.Name() == p.Name())
	n = &p
	fmt.Println("through a pointer:", n.Name(), n.Name() == p.Outer.Name())

	a := struct{ aliases.Outer }{aliases.New("Dave")}
	n = a
	fmt.Println("a field with another name on one system:", n.Name(), n.Name() == a.Name())
	n = &a
	fmt.Println("through a pointer:", n.Name(), n.Name() == a.Outer.Name())
}
