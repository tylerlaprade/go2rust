package plain

import (
	"go/importer"
	"go/types"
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

func TestAGeneratorMadeForNothing(t *testing.T) {
	for clock, want := range map[string]string{
		"Unix":     "fastrand::Rng::with_seed(UNIX_EPOCH.elapsed().unwrap_or_default().as_secs());",
		"UnixNano": "fastrand::Rng::with_seed(UNIX_EPOCH.elapsed().unwrap_or_default().as_nanos() as u64);",
	} {
		out := Emit(checked(t, "package main\nimport (\"math/rand\";\"time\")\nfunc main(){rand.New(rand.NewSource(time.Now()."+clock+"()));time.Sleep(time.Second)}"))
		if len(out.Refusals) > 0 || !out.Random || !strings.Contains(out.Files[0].Rust, want) || !strings.Contains(out.Files[0].Rust, "use std::time::{Duration, UNIX_EPOCH};") {
			t.Errorf("%s: %v %v", clock, out.Refusals, out.Files)
		}
	}
	for _, code := range []string{
		"r:=rand.New(rand.NewSource(time.Now().Unix()));_=r.Intn(2)",
		"rand.New(rand.NewSource(7))",
		"rand.New(rand.NewSource(time.Now().Add(time.Second).Unix()))",
		"_=rand.New(rand.NewSource(time.Now().Unix()))",
	} {
		if len(Check(checked(t, "package main\nimport (\"math/rand\";\"time\")\nfunc main(){"+code+";time.Sleep(time.Second)}"))) == 0 {
			t.Errorf("accepted %s", code)
		}
	}
}

func TestTheSharedNumbersSeededFromTheClock(t *testing.T) {
	const program = "package main\nimport (\"fmt\";\"math/rand\";\"time\")\nfunc main(){rand.Seed(SEED);fmt.Println(rand.Intn(1));time.Sleep(time.Second)}"
	for _, tc := range []struct{ version, seed, want, why string }{
		{"go1.21", "time.Now().UnixNano()", "fastrand::seed(UNIX_EPOCH.elapsed().unwrap_or_default().as_nanos() as u64);", ""},
		{"go1.23.4", "time.Now().Unix()", "fastrand::seed(UNIX_EPOCH.elapsed().unwrap_or_default().as_secs());", ""},
		{"go1.21", "42", "", "always the same in Go"},
		{"go1.24", "time.Now().UnixNano()", "", "does nothing from Go 1.24 on"},
		{"", "time.Now().UnixNano()", "", "does nothing from Go 1.24 on"},
	} {
		out := Emit(checkedWith(t, types.Config{Importer: importer.Default(), GoVersion: tc.version}, strings.Replace(program, "SEED", tc.seed, 1)))
		if tc.why != "" {
			if !strings.Contains(strings.Join(Check(checkedWith(t, types.Config{Importer: importer.Default(), GoVersion: tc.version}, strings.Replace(program, "SEED", tc.seed, 1))), "\n"), tc.why) {
				t.Errorf("%s %s: %v", tc.version, tc.seed, out.Refusals)
			}
			continue
		}
		if len(out.Refusals) > 0 || !strings.Contains(out.Files[0].Rust, tc.want) {
			t.Errorf("%s %s: %v %v", tc.version, tc.seed, out.Refusals, out.Files)
		}
	}
}
