package plain

import (
	"strings"
	"testing"
)

const held = `package main
import ("fmt"; "strings")
type badge struct { name string; count int }
func (b badge) size() int { return b.count }
func (b *badge) bump() int { b.count++; return b.count }
func (b *badge) note(s string) { b.count += len(s) }
type kind string
const red, blue = kind("red"), kind("blue")
func (k kind) text() string { return string(k) }
func quiet() { fmt.Print(strings.TrimSpace("")) }
`

func TestHowAValueIsHeld(t *testing.T) {
	for _, test := range []struct {
		name, source string
		wants        []string
	}{
		{"compared in a loop", `func main() { all := []badge{{"a", 1}}; b := badge{"b", 2}; for _, c := range all { fmt.Println(c == b) } }`, []string{"*c == b"}},
		{"a method on a lent copy of a pointer", `func main() { b := &badge{}; c := b; for _, p := range []*badge{b, c} { fmt.Println(p.size()) } }`, []string{"(**p).clone().size()"}},
		{"a method named Clone on a shared record", `func (b badge) Clone() badge { b.count++; return b }; func main() { b := &badge{}; c := b; d := c.Clone(); fmt.Println(d.count) }`, []string{"Badge::clone("}},
		{"a method named Drop on a shared record", `func (b *badge) Drop() int { return b.count }; func main() { b := &badge{}; c := b; fmt.Println(c.Drop()) }`, []string{"Badge::drop(&c)"}},
		{"a method named Into on text", `func (k kind) Into() string { return string(k) }; func main() { k := red; fmt.Println(k.Into()) }`, []string{"Kind::into(k)"}},
		{"text joined from a lent record", `func (b *badge) loud() string { s := b.name + "!"; return s }; func main() { b := badge{}; fmt.Println(b.loud()) }`, []string{`self.name.clone() + "!"`}},
		{"a switch on text with methods", `func main() { k := red; switch k { case red: fmt.Println(1); case "blue": fmt.Println(2) } }`, []string{"match k {", "RED =>", `Kind("blue") =>`, "PartialEq, Eq"}},
		{"a switch on text in a map", `func main() { all := map[string]kind{"a": red}; switch all["a"] { case red: fmt.Println(1); case blue: fmt.Println(2) } }`, []string{"RED =>"}},
		{"trimmed text beside a change", `func main() { b := badge{"a", 1}; b.note(strings.TrimSpace(b.name)); fmt.Println(b.count) }`, []string{"b.note(&b.name.trim().to_string())"}},
		{"a nil list in a record", `type bag struct { seen []string }; func main() { b := bag{seen: nil}; fmt.Println(len(b.seen)) }`, []string{"seen: vec![]"}},
		{"a nil list in a list", `func main() { rows := [][]int{nil, {1}}; rows = append(rows, nil); fmt.Println(len(rows)) }`, []string{"vec![ vec![], ", "push(vec![])"}},
		{"a map updated at a converted key", `func main() { k := red; m := map[string]int{}; m[string(k)]++; fmt.Println(m["red"]) }`, []string{"k.0"}},
		{"gaps in an array", `type pair struct { b *badge; n int }; func main() { b := &badge{}; all := [2]pair{{b, 1}}; fmt.Println(all[1].b == nil, all[0].n) }`, []string{"b: Option<Rc<Badge>>"}},
	} {
		t.Run(test.name, func(t *testing.T) {
			out := Emit(checked(t, held+test.source))
			if len(out.Refusals) > 0 {
				t.Fatal(out.Refusals)
			}
			rust := onOneLine(rendered(out))
			for _, want := range test.wants {
				if !strings.Contains(rust, want) {
					t.Errorf("lacks %q:\n%s", want, rust)
				}
			}
		})
	}
}

func TestAValueComesBeforeItsTarget(t *testing.T) {
	for _, test := range []struct{ name, source, before, after string }{
		{"a map", `func main() { b := badge{}; m := map[int]int{}; m[b.count] = b.bump(); fmt.Println(len(m)) }`, "= b.bump();", "insert(b.count, value1)"},
		{"a field of a shared record found by another", `type room struct { b *badge }; func swap(r *room) int { r.b = &badge{}; return 7 }; func main() { r := &room{&badge{}}; q := r; r.b.count = swap(q); fmt.Println(r.b.count) }`, "= swap(q.clone());", "count.set("},
		{"a whole shared record", `func next() int { return 1 }; func find() *badge { return nil }; func main() { b := find(); c := b; *b = badge{"z", next()}; fmt.Println(c.count) }`, "next()", ".replace("},
		{"several at once", `func main() { b := badge{}; l, n := []int{0, 0}, 0; l[b.count], n = 7, b.bump(); fmt.Println(l[0], n) }`, "b.bump()", "b.count as usize"},
	} {
		t.Run(test.name, func(t *testing.T) {
			out := Emit(checked(t, held+test.source))
			if len(out.Refusals) > 0 {
				t.Fatal(out.Refusals)
			}
			_, body, _ := strings.Cut(onOneLine(rendered(out)), "fn main()")
			value, target := strings.Index(body, test.before), strings.Index(body, test.after)
			if value < 0 || target < value {
				t.Errorf("want %q before %q in %s", test.before, test.after, body)
			}
		})
	}
}

func TestBorrowsThatCannotBeTaken(t *testing.T) {
	for source, want := range map[string]string{
		`type unit struct { at badge }; func main() { units := []*unit{{}}; units[0].at.bump(); fmt.Println(units[0].at.count) }`: "a part of a shared record is changed by a call",
		`func main() { b := badge{"a", 1}; fmt.Println(strings.TrimSpace(b.name), b.bump()) }`:                                    "one part of this reads a record that another part changes",
	} {
		out := Emit(checked(t, held+source))
		found := false
		for _, r := range out.Refusals {
			found = found || strings.Contains(r.Reason, want)
		}
		if !found {
			t.Errorf("%s should be refused with %q: %v", source, want, out.Refusals)
		}
	}
}
