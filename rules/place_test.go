package rules

import (
	"strings"
	"testing"
)

func TestPointerProjections(t *testing.T) {
	rust := emitTypes(t, `package p
type Part struct{ Count int }
func (p *Part) Inc() { p.Count++ }
func (p Part) Total() int { return p.Count }
type Outer struct{ Part }
type Nested struct{ Outer }
type Link struct{ *Part }
type Grid [2][3]int
func Field(p *Part) *int { return &p.Count }
func Cell(g *Grid, x, y int) int { return g[y][x] }
func Update(g *Grid, x, y, n int) { g[y][x] = n }
`)
	for _, want := range []string{
		"get!(p.Count)", "set!(p.Count = ", "addr!(p.Count)",
		"get!(g.0[go_index(", "set!(g.0[go_index(",
		"Part::Inc(addr!(p_.Part))", "Part::Inc(get!(p_.Part))",
		"Part::Total(get!(p_.Part))", "Part::Total(get!(p_.Part).load())",
		"Part::Total(get!(p_.Outer.Part))", "Part::Inc(addr!(p_.Outer.Part))",
	} {
		if !strings.Contains(rust, want) {
			t.Errorf("missing %q in:\n%s", want, rust)
		}
	}
	for _, borrow := range []string{".with(", ".with_mut(", ".project("} {
		if strings.Contains(rust, borrow) {
			t.Errorf("whole-object borrow %q in:\n%s", borrow, rust)
		}
	}
}

func TestFieldReceiversUseCopies(t *testing.T) {
	rust := emitTypes(t, `package p
type Handler interface{ Serve(*Server) }
type Server struct {
	handler Handler
	ch chan int
}
func Dispatch(s *Server) int {
	s.handler.Serve(s)
	return <-s.ch
}
`)
	for _, call := range []string{"Handler::Serve(&get!(s.handler), s)", "get!(s.ch).recv()"} {
		if !strings.Contains(rust, call) {
			t.Errorf("missing %q in:\n%s", call, rust)
		}
	}
}
