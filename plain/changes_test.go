package plain

import "testing"

func TestALoopCopiesWhatItsBodyChanges(t *testing.T) {
	writesForms(t, map[string]expectedText{
		"a loop copies a record that the body can change": {
			source: `type badge struct{ name string; count int }
type shelf struct{ all []badge }
func (b *badge) bump() { b.count++; b.name += "!" }
func main() { p := &badge{"p", 1}; q := p; q.bump(); h := shelf{[]badge{{"x", 1}}}; for _, c := range h.all { h.all[0].bump(); fmt.Println(c.count, p.count) } }`,
			want: []string{"let c = c.clone();"},
		},
	})
}

func TestAListLentBesideAnItemOfIt(t *testing.T) {
	out := Emit(checked(t, `package main
import "fmt"
type dot struct{ x int }
func (d *dot) pull(all []dot) { for _, o := range all { d.x += o.x } }
func main() { dots := []dot{{1}, {2}}; for i := range dots { dots[i].pull(dots) }; fmt.Println(dots[0].x) }`))
	refusedOnce(t, out, "a call is lent a list that it changes")
}
