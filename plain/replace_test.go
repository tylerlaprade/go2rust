package plain

import "testing"

func TestARecordReplacedBesideAnotherVariableKeepsItsPointers(t *testing.T) {
	const settings = `type settings struct { name string; level int }
func raised(s settings) (settings, bool) { s.level++; return s, true }
func second(s settings) (bool, settings) { s.level++; return true, s }
`
	writesForms(t, map[string]expectedText{
		"beside a new variable": {
			source: settings + `func main() { now := settings{"base", 1}; current := &now; now, changed := settings{"prod", 8}, true; fmt.Println(current.name, now.level, changed) }`,
			want:   []string{"let (value1, changed)", "now.replace(value1);"}, not: []string{"(now, changed)"},
		},
		"from a call": {
			source: settings + `func main() { now := settings{"base", 1}; current := &now; now, changed := raised(now); fmt.Println(current.level, now.level, changed) }`,
			want:   []string{"let (value1, changed) = raised(", "now.replace(value1);"}, not: []string{"Rc::new(raised("},
		},
		"from a call that gives it second": {
			source: settings + `func main() { now := settings{"base", 1}; current := &now; changed, now := second(now); fmt.Println(current.level, now.level, changed) }`,
			want:   []string{"let (changed, value1) = second(", "now.replace(value1);"}, not: []string{"Rc::new(second("},
		},
		"with no new variable": {
			source: settings + `func main() { now, next := settings{"base", 1}, settings{"prod", 8}; current := &now; now, next = next, now; fmt.Println(current.name, now.level, next.level) }`,
			want:   []string{"now.replace("}, not: []string{"\n        now = "},
		},
	})
}
