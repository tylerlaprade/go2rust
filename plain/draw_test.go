package plain

import (
	"strings"
	"testing"
)

func TestADrawKeepsItsFunction(t *testing.T) {
	text := oneLine(t, "package main\nimport (\"fmt\";\"math/rand\")\nfunc pick(lo,hi int)int{return rand.Intn(hi-lo+1)+lo}\nfunc main(){a:=[]string{\"x\",\"y\"};j:=pick(0,len(a)-1);fmt.Println(a[j])}")
	for _, want := range []string{"fn pick(lo: isize, hi: isize) -> isize {", "fastrand::isize(0..hi - lo + 1) + lo", "let j = pick(0, a.len() as isize - 1);", "a[j as usize]"} {
		if !strings.Contains(text, want) {
			t.Errorf("no %s in %s", want, text)
		}
	}
}
