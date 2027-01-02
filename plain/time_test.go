package plain

import (
	"strings"
	"testing"
)

func TestSleep(t *testing.T) {
	out := Emit(checked(t, `package main
import "time"
const wait = 5 * time.Millisecond
func main(){
    time.Sleep(-time.Hour)
    time.Sleep(0)
    time.Sleep(wait)
    time.Sleep(time.Second)
    time.Sleep(100*time.Microsecond)
    delay:=time.Nanosecond
    time.Sleep(delay)
}`))
	if len(out.Refusals) > 0 {
		t.Fatal(out.Refusals)
	}
	rust := unmarked(out.Files[0].Rust)
	for _, want := range []string{"sleep(WAIT)", "from_millis(5)", "from_secs(1)", "from_micros(100)", "sleep(delay)"} {
		if !strings.Contains(rust, want) {
			t.Errorf("missing %s in %s", want, rust)
		}
	}
	if strings.Count(rust, "\nsleep(") != 4 || len(out.Helpers) != 0 {
		t.Fatal(rendered(out))
	}
}

func TestDurationsOutsideRustsStayNanoseconds(t *testing.T) {
	for name, body := range map[string]string{
		"taken away":       "d := time.Second; time.Sleep(time.Minute - d)",
		"negative":         "d := -time.Second; time.Sleep(d)",
		"negative name":    "const back = -time.Second; d := time.Second; time.Sleep(d); fmt.Println(d > back)",
		"negative by iota": "const (back = time.Duration(iota - 1); none; one); d := one; time.Sleep(d)",
		"a number":         "d := time.Second; fmt.Println(int64(d))",
		"from a number":    "n := 3; d := time.Duration(n); time.Sleep(d)",
		"grows":            "d := time.Second; for i := 0; i < 3; i++ { d = d + d }; time.Sleep(d)",
		"feeds itself":     "a := time.Second; b := a + time.Second; a = b; time.Sleep(a)",
		"added to":         "d := time.Second; d += time.Second; time.Sleep(d)",
		"past the largest": "d := time.Duration(1<<63 - 1); e := d; time.Sleep(time.Second); fmt.Println(d+e > d)",
		"in a list":        "d := []time.Duration{time.Second}; time.Sleep(d[0])",
	} {
		out := Emit(checked(t, "package main\nimport (\"fmt\"; \"time\")\nfunc main(){ fmt.Println(1); "+body+" }"))
		if strings.Contains(rendered(out), "sleep_nanos") {
			t.Error(name)
		}
		if len(out.Refusals) != 0 {
			t.Errorf("%s: %v", name, out.Refusals)
			continue
		}
		for _, line := range strings.Split(unmarked(out.Files[0].Rust), "\n") {
			if strings.Contains(line, "Duration") && !strings.HasPrefix(line, "use ") && !strings.HasPrefix(line, "sleep(") {
				t.Errorf("%s: %s", name, line)
			}
		}
	}
}

func TestDurationsWithoutABoundStayNanoseconds(t *testing.T) {
	for name, body := range map[string]string{
		"a converted struct": `type a struct{ d time.Duration }
type b struct{ d time.Duration }
func main() { x := a{1<<63 - 1}; y := b(x); time.Sleep(y.d) }`,
		"two results": `func both() (time.Duration, time.Duration) { return 1<<63 - 1, 1 }
func main() { a, b := both(); time.Sleep(a + b) }`,
	} {
		if durationsAreRusts([]*judge{inspect(checked(t, "package main\nimport \"time\"\n"+body))}) {
			t.Error(name)
		}
	}
}
