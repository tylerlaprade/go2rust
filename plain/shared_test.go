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

func TestPointersThatMayBeNil(t *testing.T) {
	const step = `package main
import "fmt"
type step struct { number int; before *step }
func find(n int) *step { if n > 0 { return &step{number: n} }; return nil }
`
	for source, wants := range map[string][]string{
		`func main() { s := find(1); fmt.Println(s == nil, s.number) }`:                                                                                                                   {"before: Option<Rc<Step>>", "-> Option<Rc<Step>>", "return Some(Rc::new(Step {", "before: None", "\nNone\n", "s.is_none()", "s.as_ref().unwrap().number"},
		`func main() { if s := find(1); s != nil { fmt.Println(s.number) } }`:                                                                                                             {"if let Some(s) = find(1) {", "s.number"},
		`func main() { s := find(1); if s != nil && s.number > 0 { fmt.Println(s.number) } }`:                                                                                             {"if let Some(s) = &s && s.number > 0"},
		`func depth(s *step) int { n := 0; for s != nil { n++; s = s.before }; return n }; func main() { fmt.Println(depth(find(1)), depth(nil)) }`:                                       {"while let Some(step) = &s {", "s = step.before.clone()", "depth(None)"},
		`func first(s *step) int { if s == nil { return 0 }; for s.before != nil { fmt.Println(s.number); s = s.before }; return s.number }; func main() { fmt.Println(first(find(1))) }`: {"fn first(s: Option<Rc<Step>>)", "let Some(mut s) = s else {", "while let Some(before_step) = &s.before {", "s = before_step.clone()"},
		`func (s *step) depth() int { n := 1; for s.before != nil { s = s.before; n++ }; return n }; func main() { fmt.Println((&step{before: &step{}}).depth(), find(0) == nil) }`:       {"mut self: Rc<Self>", "while let Some(before_step) = &self.before {", "self = before_step.clone();"},
		`func (s *step) older() int { if s.before == nil { return 0 }; s = s.before; return s.number }; func main() { fmt.Println((&step{before: &step{}}).older(), find(0) == nil) }`:    {"mut self: Rc<Self>", "let Some(before_step) = &self.before else {", "self = before_step.clone();"},
		`func link(s *step) { s.before = nil }; func main() { s := &step{}; link(s); fmt.Println(s.before == nil) }`:                                                                      nil,
		`func show(s *step) { fmt.Println("in"); fmt.Println(s.number) }; func main() { show(find(1)); show(nil); show(&step{}) }`:                                                        {"fn show(s: Option<&Step>)", "s.unwrap().number", "show(find(1).as_deref())", "show(None)", "show(Some(&Step {"},
		`func even(s *step) bool { return s != nil && s.number%2 == 0 }; func main() { s := find(2); fmt.Println(even(s), s == nil || s.before == nil) }`:                                 {"fn even(s: Option<&Step>)", "s.is_some_and(|s| ", "even(s.as_deref())", "s.as_ref().is_none_or(|s| s.before.is_none())"},
		`func main() { a := &step{}; b := a; fmt.Println(b == nil) }`:                                                                                                                     {"let b = Some(a)", "b.is_none()"},
		`func main() { s := find(1); if s != nil { if s == nil { return }; fmt.Println(s.number) } }`:                                                                                     {"if s.is_some() {", "let Some(s) = &s else {"},
		`func main() { a, b := find(1), &step{}; fmt.Println(a == b, a != find(2)) }`:                                                                                                     {"a.as_ref().map(Rc::as_ptr) == Some(Rc::as_ptr(&b))", "a.as_ref().map(Rc::as_ptr) != find(2).as_ref().map(Rc::as_ptr)"},
		`func main() { s := find(3); fmt.Println(s.number) }`:                                                                                                                             {"impl Drop for Step", "let mut next = self.before.take();", "while let Some(mut step) = next.and_then(Rc::into_inner) {", "next = step.before.take();"},
	} {
		out := Emit(checked(t, step+source))
		if wants == nil {
			if len(out.Refusals) == 0 {
				t.Errorf("%s should be refused", source)
			}
			continue
		}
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
		`type link struct { next *link }; func main() { a := &link{}; a = &link{a}; a.next = a }`:                                                                                 "circle",
		`type link struct { next *link }; func (l *link) end() *link { l = l.next; return l }; func main() { a := &link{&link{}}; fmt.Println(a.end() == nil) }`:                  "receiver is moved to a pointer that may be nil",
		`type dot struct { x int }; func (d *dot) other(dots []dot) int { d = &dots[0]; return d.x }; func main() { dots := []dot{{1}, {2}}; fmt.Println(dots[1].other(dots)) }`:  "inside a list",
		`type dot struct { x int }; func other(d *dot, dots []dot) int { d = &dots[0]; return d.x }; func main() { dots := []dot{{1}, {2}}; fmt.Println(other(&dots[1], dots)) }`: "inside a list",
		`func find() *badge { return nil }; func main() { find().size() }`:                                                                                                        "called on a pointer that may be nil",
		`func (b *badge) none() bool { return b == nil }; func main() { b := &badge{}; c := b; fmt.Println(c.none()) }`:                                                           "tests whether its receiver is nil",
		`type tree struct { all []*tree }; func main() { a := &tree{}; b := &tree{[]*tree{a}}; fmt.Println(len(b.all)) }`:                                                         "linked through a list",
		`type box struct { b badge }; func main() { x := &box{}; y := x; y.b = badge{}; x.b.count = 1; show(&y.b) }`:                                                              "part of a shared record",
		`type box struct { all []int }; func main() { x := &box{}; y := x; y.all = []int{1}; fmt.Println(len(x.all)) }`:                                                           "list or map inside a shared record",
		`type box struct { b *badge }; func main() { x := box{&badge{}}; y := x; fmt.Println(x == y) }`:                                                                           "hold pointers are compared",
		`func main() { b := badge{}; p := &b; fmt.Println((*badge).size(p)) }`:                                                                                                    "named without a record",
		`func see(b badge) { p := &b; q := p; q.count = 1; show(p) }; func main() { see(badge{}) }`:                                                                               "parameter, result or loop variable",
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
