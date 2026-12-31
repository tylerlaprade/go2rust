package plain

import (
	"strings"
	"testing"
)

func TestDrawnFractionRoundsLikeGo(t *testing.T) {
	p := checked(t, `package main
import ("fmt";"math/rand")
func main(){fmt.Println(rand.Float32() < 0.5)}`)
	out := Emit(p)
	if len(out.Refusals) != 0 {
		t.Fatal(out.Refusals)
	}
	if !out.Random || !out.GoNotice {
		t.Error("the program needs fastrand and Go's notice")
	}
	if rust := rendered(out); !strings.Contains(rust, "random_f32() < 0.5") {
		t.Error(rust)
	}
	if helper := out.Helpers["helpers.rs"]; !strings.Contains(helper, "as f64 / (1_u64 << 63) as f64") || !strings.Contains(helper, "if fraction < 1.0") {
		t.Error(helper)
	}
}

func TestADrawKeepsItsFunction(t *testing.T) {
	text := oneLine(t, "package main\nimport (\"fmt\";\"math/rand\")\nfunc pick(lo,hi int)int{return rand.Intn(hi-lo+1)+lo}\nfunc main(){a:=[]string{\"x\",\"y\"};j:=pick(0,len(a)-1);fmt.Println(a[j])}")
	for _, want := range []string{"fn pick(lo: isize, hi: isize) -> isize {", "fastrand::isize(0..hi - lo + 1) + lo", "let j = pick(0, a.len() as isize - 1);", "a[j as usize]"} {
		if !strings.Contains(text, want) {
			t.Errorf("no %s in %s", want, text)
		}
	}
}
