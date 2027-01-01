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
