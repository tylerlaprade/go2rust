package plain

import (
	"strings"
	"testing"
)

func TestInclusiveDraw(t *testing.T) {
	for _, tc := range []struct {
		args   string
		direct bool
	}{
		{"1,2", true},
		{"0,1<<63-1", false},
		{"-1,2", false},
	} {
		p := checked(t, "package main\nimport (\"fmt\";\"math/rand\")\nfunc pick(lo,hi int)int{return rand.Intn(hi-lo+1)+lo}\nfunc main(){a:=[]string{\"x\",\"y\",\"z\"};j:=pick("+tc.args+");fmt.Println(a[j])}")
		out := Emit(p)
		if len(out.Refusals) > 0 {
			t.Fatal(out.Refusals)
		}
		text := out.Files[0].Rust
		if strings.Contains(text, "fastrand::usize(lo..=hi)") != tc.direct || tc.direct && strings.Contains(text, " as ") {
			t.Errorf("wrong range for %s: %s", tc.args, text)
		}
	}
}

func TestDrawFromAList(t *testing.T) {
	for _, tc := range []struct{ comment, calls, want, avoid string }{
		{"", "j:=pick(0,len(a)-1);fmt.Println(a[j])", "fastrand::usize(0..a.len())", "fn pick"},
		{"", "j:=pick(1,len(a)-1);fmt.Println(a[j])", "fastrand::usize(1..a.len())", "fn pick"},
		{"// both ends count\n", "j:=pick(0,len(a)-1);fmt.Println(a[j])", "pick(0, a.len().checked_sub(1).unwrap())", "a.len())"},
		{"", "j:=pick(0,len(a)-1);k:=pick(0,1);fmt.Println(a[j],a[k])", "pick(0, a.len().checked_sub(1).unwrap())", "a.len())"},
	} {
		out := Emit(checked(t, "package main\nimport (\"fmt\";\"math/rand\")\n"+tc.comment+"func pick(lo,hi int)int{return rand.Intn(hi-lo+1)+lo}\nfunc main(){a:=[]string{\"x\",\"y\"};"+tc.calls+"}"))
		if len(out.Refusals) > 0 {
			t.Fatal(out.Refusals)
		}
		if text := out.Files[0].Rust; !strings.Contains(text, tc.want) || strings.Contains(text, tc.avoid) {
			t.Errorf("%s%s: %s", tc.comment, tc.calls, text)
		}
	}
}
