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
