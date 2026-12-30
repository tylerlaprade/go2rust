package plain

import (
	"os"
	"path/filepath"
	"strings"
	"testing"
)

func TestProgramReads(t *testing.T) {
	for _, tc := range []struct {
		body        string
		want, avoid []string
	}{
		{"input/questions", []string{"print!(", ".flush()", "if let Err(problem) = scan_line(", "if scan_uint(&mut n).is_err()"}, []string{"pub fn", "Failure", "Context", "write_bytes", "out_of_range", "expected integer", "n: usize", "count:", "text.clone()", "let (_,", ".err();"}},
		{"collections/positions", []string{"for i in 0..size", "if !seen.contains_key(", "positions.push(0)", "let first = &items[0]"}, []string{"pub fn", "key1", "value2", "as_str()", "map_or_else", "while i"}},
	} {
		data, err := os.ReadFile(filepath.Join("../cmd/go2rust/testdata/plain", tc.body, "main.go"))
		if err != nil {
			t.Fatal(err)
		}
		p := checked(t, string(data))
		out := Emit(p)
		if len(out.Refusals) != 0 {
			t.Fatal(out.Refusals)
		}
		s := out.Files[0].Rust
		for _, w := range tc.want {
			if !strings.Contains(s, w) {
				t.Errorf("missing %q", w)
			}
		}
		for _, w := range tc.avoid {
			if strings.Contains(s, w) {
				t.Errorf("unneeded %q", w)
			}
		}
	}
}

func TestResultUsedAgain(t *testing.T) {
	p := checked(t, `package main
import "fmt"
func main(){
 m:=map[string]int{"a":1}
 _,found:=m["a"]
 if found {fmt.Println(1)}
 fmt.Println(found)
 var n uint
 _,err:=fmt.Scan(&n)
 if err!=nil{fmt.Println(2)}
 fmt.Println(err==nil)
}`)
	out := Emit(p)
	if len(out.Refusals) != 0 {
		t.Fatal(out.Refusals)
	}
	s := out.Files[0].Rust
	if !strings.Contains(s, "let found = m.contains_key(") || !strings.Contains(s, "let err = scan_uint(") {
		t.Fatal(s)
	}
}
