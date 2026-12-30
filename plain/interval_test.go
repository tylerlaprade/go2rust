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
		{"0,len(a)-1", true},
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
