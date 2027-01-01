package plain

import (
	"strings"
	"testing"
)

const tally = `package main
import "fmt"
type tally struct { name string; count int; seen []string; rows [][]int }
type outer struct { inner tally }
func (t *tally) add(word string) int { t.seen = append(t.seen, word); t.count++; return t.count }
func (t *tally) size() int { return len(t.seen) }
func longest(words []string) int { return len(words) }
func main() { t := tally{name: "a"}; t.add("b"); fmt.Println(longest(t.seen), t.size()); t.use(); o := outer{}; o.inner.add("c") }
`

func TestRecordsHoldLists(t *testing.T) {
	for source, wants := range map[string][]string{
		`func (t *tally) use() { t.seen = append(t.seen, t.seen[0]) }`:                                {"seen: Vec<String>", "self.seen.push(self.seen[0].clone())", "longest(&t.seen)"},
		`func (t *tally) use() { t.rows = make([][]int, t.count); t.rows[0] = make([]int, 2) }`:       {"self.rows = vec![", "self.rows[0] = vec![0; 2]"},
		`func (t *tally) use() { t.rows[1][t.count] = t.size() }`:                                     {"self.rows[1]["},
		`func (t *tally) use() { for _, w := range t.seen { t.count += len(w) } }`:                    {"in &self.seen"},
		`func (t *tally) use() { *t = tally{seen: []string{"x"}} }`:                                   {"*self = Tally {"},
		`func (t *tally) use() { t.seen = append(t.seen, t.name+"!") }`:                               {"self.seen.push("},
		`func (t *tally) use() { t.seen = t.seen[:len(t.seen)-1] }`:                                   {"self.seen.pop().unwrap();"},
		`func (t *tally) use() { t.rows[0] = t.rows[0][:len(t.rows[0])-1] }`:                          {"self.rows[0].pop().unwrap();"},
		`func (t *tally) use() { all := []int{1, 2}; all = all[:len(all)-1]; fmt.Println(len(all)) }`: {"let mut all", "all.pop().unwrap();"},
	} {
		out := Emit(checked(t, tally+source))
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

func TestListsThatCouldBeShared(t *testing.T) {
	for source, want := range map[string]string{
		`func (t *tally) use() { u := *t; u.seen[0] = "x" }`:                                             "copied or passed",
		`func (t *tally) use() { u := outer{*t}; u.inner.add("x") }`:                                     "copied or passed",
		`func (t *tally) use() { look(*t) }; func look(t tally) {}`:                                      "copied or passed",
		`func (t *tally) use() { t.copied() }; func (t tally) copied() {}`:                               "copied or passed",
		`func (t *tally) use() { words := t.seen; words[0] = "x" }`:                                      "passed, copied or kept",
		`func (t *tally) use() { words := []string{"x"}; t.seen = words }`:                               "passed, copied or kept",
		`func (t *tally) use() { words := []string{"x"}; u := tally{seen: words}; u.add("y") }`:          "passed, copied or kept",
		`func (t *tally) use() { t.rows[0] = t.rows[1] }`:                                                "could be shared",
		`func (t *tally) use() { t.seen = append(t.seen[:1], "x") }`:                                     "no rule covers",
		`func (t *tally) use() { for _, w := range t.seen { t.add(w) } }`:                                "changes what it goes through",
		`func (t *tally) use() { for i, w := range t.seen { t.seen[i] = w + "!" } }`:                     "changes what it goes through",
		`func (t *tally) use() { t.seen[t.add("x")] = "y" }`:                                             "found by reading it",
		`func (t *tally) use() { fmt.Println(t.rows[t.add("x")][0]) }`:                                   "found by changing it",
		`func (t *tally) use() { t.rows[0][0] = t.add("x") }`:                                            "its own assignment waits for",
		`func (t *tally) use() { t.fill(t.seen) }; func (t *tally) fill(w []string) { t.add(w[0]) }`:     "lent a list from a record that it changes",
		`func (t *tally) use() { t.seen = append(t.seen, fmt.Sprintf("%d", t.add("x"))) }`:               "no rule covers this append",
		`func (t *tally) use() { p := &t.rows[0][0]; *p = 1 }`:                                           "it uses &",
		`func (t *tally) use() { all := map[string][]int{}; all["a"] = append(all["a"], 1) }`:            "no rule covers",
		`type kept struct { all map[string]int }; func (t *tally) use() { k := kept{}; k.all["a"] = 1 }`: "no rule covers",
	} {
		out := Emit(checked(t, tally+source))
		found := false
		for _, r := range out.Refusals {
			found = found || strings.Contains(r.Reason, want)
		}
		if !found {
			t.Errorf("%s should be refused with %q: %v", source, want, out.Refusals)
		}
	}
}
