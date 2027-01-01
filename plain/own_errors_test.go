package plain

import (
	"strings"
	"testing"
)

const lostError = `package main
import "fmt"
type lost string
func (l lost) Error() string { return string(l) }
const nowhere = lost("nowhere")
type spot struct{ x int }
func find(n int) (int, error) { if n > 1 { return 0, nowhere }; return n, nil }
`

func TestTheProgramsOwnErrorIsReturnedAsAResult(t *testing.T) {
	for name, test := range map[string]struct {
		body  string
		wants []string
	}{
		"beside a value": {`func main() { x, err := find(2); if err != nil { fmt.Println(err); return }; fmt.Println(x) }`,
			[]string{"fn find(n: isize) -> Result<isize, Lost>", "return Err(NOWHERE);", "Ok(n) }", `Err(err) => { println!("{}", err.error()); return; }`}},
		"passed on": {`func twice(n int) (int, error) { x, err := find(n); if err != nil { return 0, err }; return 2 * x, nil }
func main() { x, err := twice(2); if err != nil { fmt.Println("bad"); return }; fmt.Println(x) }`,
			[]string{"fn twice(n: isize) -> Result<isize, Lost>", "let x = find(n)?;", "let Ok(x) = twice(2) else {"}},
		"beside a record nobody reads": {`func at(n int) (*spot, error) { var s spot; if n > 1 { return &s, nowhere }; s.x = n; return &s, nil }
func main() { s, err := at(1); if err != nil { fmt.Println(err); return }; q := s; q.x++; fmt.Println(s.x) }`,
			[]string{"-> Result<Rc<Spot>, Lost>", "return Err(NOWHERE);", "Ok(Rc::new(s))"}},
		"beside an empty record": {`func at(n int) (*spot, error) { if n > 1 { return &spot{}, nowhere }; return &spot{n}, nil }
func main() { s, err := at(1); if err != nil { fmt.Println(err); return }; q := s; q.x++; fmt.Println(s.x) }`,
			[]string{"-> Result<Rc<Spot>, Lost>", "return Err(NOWHERE);"}},
		"alone": {`func check(n int) error { if n > 1 { return nowhere }; return nil }
func main() { if err := check(2); err != nil { fmt.Println(err) } }`,
			[]string{"fn check(n: usize) -> Result<(), Lost>", "if let Err(err) = check(2) {", "Ok(())"}},
		"made from text": {`func check(name string) error { return lost("no " + name) }
func main() { if err := check("a"); err != nil { fmt.Println(err.Error()) } }`,
			[]string{"-> Result<(), Lost>", "Err(Lost("}},
		"its text kept": {`func main() { _, err := find(2); if err != nil { s := err.Error(); fmt.Println(len(s)) } }`,
			[]string{"let s = err.error();"}},
		"with a method that takes an error": {`func (l lost) Is(target error) bool { return l == target }
func main() { x, err := find(2); if err != nil { fmt.Println(err); return }; fmt.Println(x) }`,
			[]string{"Result<isize, Lost>", "target: Option<Lost>"}},
		"compared": {`func main() { _, err := find(2); fmt.Println(err == nowhere) }`,
			[]string{"(isize, Option<Lost>)"}},
		"kept in a variable": {`func main() { _, err := find(2); last := err; fmt.Println(last) }`,
			[]string{"(isize, Option<Lost>)"}},
		"beside a value that is read": {`func main() { x, err := find(2); if err != nil { fmt.Println(x, err) } }`,
			[]string{"(isize, Option<Lost>)"}},
	} {
		t.Run(name, func(t *testing.T) {
			out := Emit(checked(t, lostError+test.body))
			if len(out.Refusals) > 0 {
				t.Fatal(out.Refusals)
			}
			text := onOneLine(rendered(out))
			for _, want := range test.wants {
				if !strings.Contains(text, want) {
					t.Errorf("%s isn't in\n%s", want, text)
				}
			}
			for _, other := range []string{"Failure", "Box<dyn"} {
				if strings.Contains(text, other) {
					t.Errorf("it has a second kind of error, %s:\n%s", other, text)
				}
			}
		})
	}
}
