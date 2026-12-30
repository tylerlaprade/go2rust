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
	rust := out.Files[0].Rust
	for _, want := range []string{"from_millis(5)", "from_secs(1)", "from_micros(100)", "sleep_nanos(delay)"} {
		if !strings.Contains(rust, want) {
			t.Errorf("missing %s in %s", want, rust)
		}
	}
	if strings.Count(rust, "std::thread::sleep") != 3 || !strings.Contains(out.Helpers["helpers.rs"], "nanos>0") {
		t.Fatal(rendered(out))
	}
}
