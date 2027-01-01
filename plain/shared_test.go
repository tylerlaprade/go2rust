package plain

import (
	"strings"
	"testing"
)

func TestSharedRecordsAreCounted(t *testing.T) {
	for source, wants := range map[string][]string{
		`func main() { b := badge{}; p := &b; b.count = 5; show(p) }`:                                                                        {"let b = Rc::new(Badge {", "let p = b.clone()", "count: Cell<isize>", "name: String", "b.count.set(5)", "show(&p)", "fn show(b: &Badge)"},
		`func main() { p := &badge{}; q := p; q.count += 5; show(p) }`:                                                                       {"let q = p.clone()", "q.count.set(q.count.get() + 5)"},
		`func main() { p := &badge{}; p = &badge{"b", 1}; show(p) }`:                                                                         {"p = Rc::new(Badge {"},
		`func main() { p := &badge{}; fmt.Println(p == p) }`:                                                                                 {"Rc::ptr_eq(&p, &p)"},
		`func main() { all := []*badge{{"a", 1}}; show(all[0]) }`:                                                                            {"Vec<Rc<Badge>>", "Rc::new(Badge {", "show(&all[0])"},
		`type box struct { b *badge }; func main() { x := box{&badge{}}; show(x.b) }`:                                                        {"b: Rc<Badge>", "show(&x.b)", "#[derive(Clone, Default)]\nstruct Box"},
		`type box struct { b *badge }; func main() { x := &box{&badge{}}; y := x; y.b = &badge{"b", 1}; show(x.b) }`:                         {"b: RefCell<Rc<Badge>>", "y.b.replace(Rc::new(Badge {", "show(&x.b())"},
		`func (b *badge) keep() *badge { return b }; func main() { b := badge{"a", 1}; p := b.keep(); q := p; q.count = b.bump(); show(p) }`: {"b.clone().keep()", "fn bump(&self)"},
		`func keep(b *badge) *badge { return b }; func main() { b := badge{}; show(keep(&b)) }`:                                              {"fn keep(b: Rc<Badge>) -> Rc<Badge>", "show(&keep(b.clone()))"},
		`func (b *badge) me() *badge { return b }; func main() { b := &badge{"a", 1}; show(b.me()) }`:                                        {"self: Rc<Self>", "b.clone()."},
		`func main() { b := badge{"a", 1}; p := &b; b.name += "!"; show(p); rename(p, p.name + "?") }`:                                       {"name: RefCell<String>", "RefCell::new(\"a\".to_string())", "b.name.replace(b.name() + \"!\")", "fn name(&self) -> String", "rename(&p, p.name() + "},
		`func main() { b := badge{"a", 1}; p := &b; was := *p; *p = badge{"b", 2}; b = was; show(p) }`:                                       {"let was = (*p).clone()", "p.replace(Badge {", "b.replace(was", "self.name.replace(other.name.into_inner())", "self.count.set(other.count.get())"},
	} {
		out := Emit(checked(t, badge+source))
		if len(out.Refusals) > 0 {
			t.Errorf("%s: %v", source, out.Refusals)
			continue
		}
		rust := rendered(out)
		for _, want := range wants {
			if !strings.Contains(rust, want) {
				t.Errorf("%s lacks %q:\n%s", source, want, rust)
			}
		}
	}
}

func TestSharedRecordsThatAreRefused(t *testing.T) {
	for source, want := range map[string]string{
		`type link struct { next *link }; func main() { a := &link{}; a = &link{a}; a.next = a }`:                       "circle",
		`type box struct { b badge }; func main() { x := box{}; p := &x.b; x.b.count = 1; show(p) }`:                    "address of a record inside another",
		`type box struct { b badge }; func main() { x := &box{}; y := x; y.b = badge{}; x.b.count = 1; show(&y.b) }`:    "part of a shared record",
		`type box struct { all []int }; func main() { x := &box{}; y := x; y.all = []int{1}; fmt.Println(len(x.all)) }`: "list or map inside a shared record",
		`type box struct { b *badge }; func main() { x := box{&badge{}}; y := x; fmt.Println(x == y) }`:                 "hold pointers are compared",
		`func main() { b := badge{}; p := &b; fmt.Println((*badge).size(p)) }`:                                          "named without a record",
		`func see(b badge) { p := &b; q := p; q.count = 1; show(p) }; func main() { see(badge{}) }`:                     "parameter, result or loop variable",
	} {
		out := Emit(checked(t, badge+source))
		found := false
		for _, r := range out.Refusals {
			found = found || strings.Contains(r.Reason, want)
		}
		if !found {
			t.Errorf("%s should be refused with %q: %v", source, want, out.Refusals)
		}
	}
}
