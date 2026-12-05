// *p put into an interface value is a copy of what p points to then: a
// later change through p does not reach it, as with a struct variable.
package main

import "fmt"

type Named interface{ Label() string }

type Admin struct {
	Name  string
	Perms []string
}

func (a Admin) Label() string { return fmt.Sprintf("admin:%s%v", a.Name, a.Perms) }

func show(n Named) string { return n.Label() }

func pick(p *Admin) Named { return *p }

func main() {
	adm := &Admin{Name: "root", Perms: []string{"r"}}
	ns := []Named{*adm}
	var one Named = *adm
	m := map[string]Named{"a": *adm}
	shown := show(*adm)
	picked := pick(adm)
	ns = append(ns, *adm)
	adm.Name = "changed"
	adm.Perms = append(adm.Perms, "w")
	fmt.Println(ns[0].Label(), ns[1].Label(), one.Label(), m["a"].Label())
	fmt.Println(shown, picked.Label(), adm.Label())
	s := Admin{Name: "plain"}
	var two Named = s
	s.Name = "plain2"
	fmt.Println(two.Label(), s.Label())
}
