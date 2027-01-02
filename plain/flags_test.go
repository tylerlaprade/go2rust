package plain

import (
	"strings"
	"testing"
)

func TestDurationFlag(t *testing.T) {
	for _, declaration := range []string{"wait :=", "var wait ="} {
		out := Emit(checked(t, `package main
import (f "flag"; "time")
func main() { `+declaration+` f.Duration("wait", 100*time.Millisecond, "delay"); f.Parse(); for { time.Sleep(*wait) } }`))
		if len(out.Refusals) > 0 {
			t.Fatal(out.Refusals)
		}
		if !strings.Contains(rendered(out), "duration_flag(") {
			t.Fatal(rendered(out))
		}
	}
}

func TestRefuseDurationFlag(t *testing.T) {
	const register = `d := flag.Duration("d", 0, "delay");`
	for _, body := range []string{
		register + `println(*d)`,
		register + `println(*d); flag.Parse()`,
		register + `flag.Parse(); flag.Parse(); println(*d)`,
		register + `if true { flag.Parse() }; println(*d)`,
		register + `flag.Parse(); alias:=d; println(*alias)`,
		register + `flag.Parse(); *d=1; println(*d)`,
		register + `flag.Parse(); *d++`,
		register + `flag.Parse(); println(d==nil)`,
		register + `flag.Duration("x",0,""); flag.Parse(); println(*d)`,
		`name:="d"; d:=flag.Duration(name,0,""); flag.Parse(); println(*d)`,
		`d:=flag.Duration("-bad",0,""); flag.Parse(); println(*d)`,
	} {
		if out := Emit(checked(t, `package main; import "flag"; func main(){`+body+`}`)); len(out.Refusals) == 0 {
			t.Errorf("accepted %s", body)
		}
	}
}
