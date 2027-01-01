package plain

import (
	"go/importer"
	"go/types"
	"strings"
	"testing"

	"golang.org/x/tools/go/packages"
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

func atVersion(t *testing.T, version, body string) *packages.Package {
	t.Helper()
	return checkedWith(t, types.Config{Importer: importer.Default(), GoVersion: version}, "package main\nimport (\"fmt\";\"math/rand\";\"time\")\nfunc main(){"+body+";fmt.Println(rand.Intn(1));time.Sleep(time.Second)}")
}

func TestAGeneratorSeededFromTheClock(t *testing.T) {
	const clock = "UNIX_EPOCH.elapsed().unwrap_or_default()"
	for body, wants := range map[string][]string{
		"rand.New(rand.NewSource(time.Now().Unix()))":                                                                                    {"fastrand::Rng::with_seed(" + clock + ".as_secs());"},
		"r:=rand.New(rand.NewSource(time.Now().UnixNano()));fmt.Println(r.Intn(6)+1)":                                                    {"let mut r = fastrand::Rng::with_seed(" + clock + ".as_nanos() as u64);", "r.isize(0..6) + 1"},
		"r:=rand.New(rand.NewSource(time.Now().Unix()));for i:=0;i<3;i++{fmt.Println(r.Intn(i+1),r.Intn(2))}":                            {"let mut r = ", "r.isize(0..i + 1)", "r.isize(0..2)"},
		"r:=rand.New(rand.NewSource(time.Now().Unix()));func(){fmt.Println(r.Intn(6))}()":                                                {"let mut r = ", "r.isize(0..6)"},
		"r,a:=1,[]int{1,2};{r:=rand.New(rand.NewSource(time.Now().Unix()));fmt.Println(a[r.Intn(len(a))])};fmt.Println(r)":               {"let mut r = ", "a[r.isize(0..a.len() as isize) as usize]"},
		"r:=rand.New(rand.NewSource(time.Now().Unix()));s:=rand.New(rand.NewSource(time.Now().Unix()));fmt.Println(r.Intn(s.Intn(4)+1))": {"let mut r = ", "let mut s = ", "r.isize(0..s.isize(0..4) + 1)"},
	} {
		for _, version := range []string{"go1.21", "go1.27"} {
			out := Emit(atVersion(t, version, body))
			if len(out.Refusals) > 0 {
				t.Errorf("%s: %v", body, out.Refusals)
				continue
			}
			text := onOneLine(out.Files[0].Rust)
			for _, want := range append(wants, "use std::time::{Duration, UNIX_EPOCH};") {
				if !out.Random || !strings.Contains(text, want) {
					t.Errorf("%s: no %s in %s", body, want, text)
				}
			}
		}
	}
}

func TestAGeneratorThatCouldDiffer(t *testing.T) {
	const made = "r:=rand.New(rand.NewSource(time.Now().Unix()));"
	for body, why := range map[string]string{
		"r:=rand.New(rand.NewSource(7));fmt.Println(r.Intn(2))":                                  "a fixed seed has no rule",
		"rand.New(rand.NewSource(7))":                                                            "a fixed seed has no rule",
		"r:=rand.New(rand.NewSource(time.Now().Add(time.Second).Unix()));fmt.Println(r.Intn(2))": "the clock in seconds or nanoseconds",
		"s:=rand.NewSource(time.Now().Unix());r:=rand.New(s);fmt.Println(r.Intn(2))":             "source is made somewhere else",
		"fmt.Println(rand.New(rand.NewSource(time.Now().Unix())).Intn(2))":                       "needs its own local variable",
		made + "r=rand.New(rand.NewSource(time.Now().Unix()));fmt.Println(r.Intn(2))":            "needs its own local variable",
		made + "fmt.Println(r.Float64())":                                                        "no rule covers Float64 of a random generator",
		made + "q:=r;fmt.Println(q.Intn(2))":                                                     "other than by calling a method",
		made + "func(g *rand.Rand){fmt.Println(g.Intn(2))}(r)":                                   "other than by calling a method",
		made + "f:=r.Intn;fmt.Println(f(2))":                                                     "other than by calling a method",
		made + "f:=func()int{return r.Intn(2)};fmt.Println(f())":                                 "a closure draws from a random generator",
		made + "fmt.Println(r.Intn(r.Intn(2)+1))":                                                "inside its own call",
		made + "fmt.Println(r.Intn(int(time.Now().Unix())))":                                     "it uses time.Now",
	} {
		if whys := strings.Join(Check(atVersion(t, "go1.27", body)), "\n"); !strings.Contains(whys, why) {
			t.Errorf("%s: no %q in %s", body, why, whys)
		}
	}
}

func TestTheSharedNumbersSeededFromTheClock(t *testing.T) {
	for _, tc := range []struct{ version, clock, want string }{
		{"go1.21", "UnixNano", "fastrand::seed(UNIX_EPOCH.elapsed().unwrap_or_default().as_nanos() as u64);"},
		{"go1.23.4", "Unix", "fastrand::seed(UNIX_EPOCH.elapsed().unwrap_or_default().as_secs());"},
		{"", "Unix", "fastrand::seed(UNIX_EPOCH.elapsed().unwrap_or_default().as_secs());"},
		{"go1.24", "UnixNano", ""},
		{"go1.27.5", "Unix", ""},
	} {
		out := Emit(atVersion(t, tc.version, "rand.Seed(time.Now()."+tc.clock+"())"))
		if len(out.Refusals) > 0 {
			t.Errorf("%s: %v", tc.version, out.Refusals)
			continue
		}
		if said := out.LeftOut; (len(said) == 0) != (tc.want != "") {
			t.Errorf("%s: said %v", tc.version, said)
		}
		text := out.Files[0].Rust
		if !strings.Contains(text, tc.want) || strings.Contains(text, "UNIX_EPOCH") != (tc.want != "") || !strings.Contains(text, "fastrand::isize(0..1)") {
			t.Errorf("%s: %s", tc.version, text)
		}
	}
}

func TestASeedThatGoIgnores(t *testing.T) {
	for body, why := range map[string]string{
		"rand.Seed(42)": "a fixed seed has no rule",
		"n:=int64(7);rand.Seed(n);fmt.Println(n)":                          "a seed needs to be the clock",
		"rand.Seed(time.Now().UnixNano()+1)":                               "a seed needs to be the clock",
		"rand.Seed(int64(time.Now().Nanosecond()))":                        "a seed needs to be the clock",
		"n:=3;rand.Seed(int64(n*2)-time.Now().UnixMilli());fmt.Println(n)": "a seed needs to be the clock",
	} {
		if whys := strings.Join(Check(atVersion(t, "go1.23", body)), "\n"); !strings.Contains(whys, why) {
			t.Errorf("%s: no %q in %s", body, why, whys)
		}
		out := Emit(atVersion(t, "go1.24", body))
		if len(out.Refusals) > 0 {
			t.Errorf("%s: %v", body, out.Refusals)
			continue
		}
		if text := out.Files[0].Rust; strings.Contains(text, "seed") || strings.Contains(text, "UNIX_EPOCH") {
			t.Errorf("%s: %s", body, text)
		}
		if said := out.LeftOut; len(said) != 1 || said[0].Reason != "rand.Seed does nothing from Go 1.24 on" || said[0].Position.Line == 0 {
			t.Errorf("%s: said %v", body, said)
		}
	}
	for _, body := range []string{
		"n:=int64(0);rand.Seed(1/n)",
		"a:=[]int64{1};rand.Seed(a[0])",
		"f:=func()int64{fmt.Println(1);return 1};rand.Seed(f())",
		"rand.Seed(rand.Int63())",
	} {
		if whys := strings.Join(Check(atVersion(t, "go1.24", body)), "\n"); !strings.Contains(whys, "working out an unused seed could do something else") {
			t.Errorf("%s: %s", body, whys)
		}
	}
}
