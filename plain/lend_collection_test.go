package plain

import (
	"strings"
	"testing"
)

const pointed = `package main
import "fmt"
func add(names *[]string, name string) { *names = append(*names, name) }
func count(names *[]string) int { return len(*names) }
func mark(seen *map[string]bool, name string) { (*seen)[name] = true }
func has(seen *map[string]bool, name string) bool { return (*seen)[name] }
`

func TestListsAndMapsAreLentToCalls(t *testing.T) {
	for source, wants := range map[string][]string{
		`func unused(line string, set *map[string]bool) string { return line }
func table() map[string]bool { m := make(map[string]bool); m["a"] = true; return m }
func main() { set := table(); for _, l := range []string{"a", "b"} { fmt.Println(unused(l, &set)) } }`: {"set: &HashMap<String, bool>", ", &set)"},
		`func main() { all := []string{}; add(&all, "a"); fmt.Println(count(&all)) }`:                    {"fn add(names: &mut Vec<String>", "names.push(", "fn count(names: &[String])", "names.len()", "add(&mut all, ", "count(&all)"},
		`func main() { m := map[string]bool{}; mark(&m, "a"); fmt.Println(has(&m, "a"), has(&m, "b")) }`: {"fn mark(seen: &mut HashMap<String, bool>", "seen.insert(", "fn has(seen: &HashMap<String, bool>", "mark(&mut m, ", "has(&m, "},
		`func forget(m *map[string]int, k string) { delete(*m, k); (*m)["n"]++ }
func main() { m := map[string]int{"a": 1}; forget(&m, "a"); fmt.Println(len(m), m["n"]) }`: {"m: &mut HashMap<String, isize>", "m.remove(", "forget(&mut m, "},
		`func sum(all *[]int) int { n := 0; for _, x := range *all { n += x }; return n }
func zero(all *[]int) { for i := range *all { (*all)[i] = 0 }; (*all)[0]++ }
func main() { all := []int{1, 2}; fmt.Println(sum(&all)); zero(&all); fmt.Println(sum(&all)) }`: {"fn sum(all: &[isize])", "fn zero(all: &mut Vec<isize>)", "all[i] = 0;", "all[0] += 1;"},
		`func each(names *[]string) { for _, n := range *names { fmt.Println(n) }; add(names, "z"); for i, n := range *names { fmt.Println(i, n) } }
func main() { all := []string{"a"}; each(&all); fmt.Println(len(all)) }`: {"for n in names.iter()", "add(names, "},
		`func pass(names *[]string) int { return count(names) + length(*names) }
func length(all []string) int { return len(all) }
func main() { all := []string{"a"}; fmt.Println(pass(&all)) }`: {"count(names)", "length(names)"},
		`func renew(names *[]string) { *names = []string{"b"}; *names = (*names)[:len(*names)-1] }
func main() { all := []string{"a"}; renew(&all); fmt.Println(len(all)) }`: {"*names = vec![", "names.pop().unwrap();"},
		`type bag struct { names []string }
func main() { b := bag{}; add(&b.names, "a"); fmt.Println(len(b.names)) }`: {"add(&mut b.names, "},
		`func outer(names []string) int { return count(&names) }
func main() { fmt.Println(outer([]string{"a"})) }`: {"count(names)"},
	} {
		out := Emit(checked(t, pointed+source))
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

func TestListAndMapPointersThatAreKept(t *testing.T) {
	for source, want := range map[string]string{
		`type book struct { names *[]string }; func main() { all := []string{}; b := book{&all}; fmt.Println(len(*b.names)) }`:                              "no rule covers the type *[]string",
		`func same(names *[]string) *[]string { return names }; func main() { all := []string{}; fmt.Println(len(*same(&all))) }`:                           "no rule covers the type *[]string",
		`func main() { all := []string{}; p := &all; fmt.Println(len(*p)) }`:                                                                                "no rule covers the type *[]string",
		`func none(names *[]string) bool { return names == nil }; func main() { all := []string{}; fmt.Println(none(&all)) }`:                               "no rule covers the type *[]string",
		`func take(names *[]string) { kept := *names; kept[0] = "b" }; func main() { all := []string{"a"}; take(&all); fmt.Println(all[0]) }`:               "passed, copied or kept",
		`func two(a, b *[]string) { *a = append(*a, (*b)[0]) }; func main() { all := []string{"a"}; two(&all, &all); fmt.Println(len(all)) }`:               "lent the same record twice",
		`func put(all []string) { add(&all, "b") }; func main() { all := []string{"a"}; put(all); fmt.Println(len(all)) }`:                                  "a borrowed list is",
		`type badge struct { n int }; func first(all *[]*badge) int { return (*all)[0].n }; func main() { all := []*badge{{1}}; fmt.Println(first(&all)) }`: "no rule covers the type *[]*",
	} {
		out := Emit(checked(t, pointed+source))
		found := false
		for _, r := range out.Refusals {
			found = found || strings.Contains(r.Reason, want)
		}
		if !found {
			t.Errorf("%s should be refused with %q: %v", source, want, out.Refusals)
		}
	}
}
