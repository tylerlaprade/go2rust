package plain

import (
	"strings"
	"testing"
)

func TestAZeroValueThatNobodyReadsIsLeftOut(t *testing.T) {
	out := Emit(checked(t, `package main
import "fmt"
type lost string
func (l lost) Error() string { return string(l) }
type spot struct { name string; x int }
func at(n int) (spot, error) {
	var none spot
	if n > 1 { return none, lost("gone") }
	return spot{"a", n}, nil
}
func main() { s, err := at(1); if err != nil { fmt.Println(err); return }; fmt.Println(s.name, s.x) }
`))
	if len(out.Refusals) > 0 {
		t.Fatal(out.Refusals)
	}
	if text := rendered(out); strings.Contains(text, "none") {
		t.Errorf("a value nobody reads is written:\n%s", text)
	}
	if len(out.LeftOut) != 1 || out.LeftOut[0].Position.Line != 7 || !strings.Contains(out.LeftOut[0].Reason, "none") {
		t.Errorf("the owner is told %v", out.LeftOut)
	}
}
