package plain

import (
	"strings"
	"testing"
)

func TestScans(t *testing.T) {
	p := checked(t, `package main
import "fmt"
func main(){
 name:=""
 _,err:=fmt.Scanln(&name)
 if err!=nil{fmt.Println(err)}
 var n uint
 fmt.Scan(&n)
 fmt.Println(name,n)
 fmt.Scanln()
}
`)
	out := Emit(p)
	if len(out.Refusals) != 0 {
		t.Fatal(out.Refusals)
	}
	rust := out.Files[0].Rust
	helper := out.Helpers["input.rs"]
	for _, avoid := range []string{"Mutex", "with_input", "pending.clear()", "let start", "static READER"} {
		if strings.Contains(helper, avoid) {
			t.Errorf("input kept %q", avoid)
		}
	}
	if !strings.Contains(helper, "discarded") {
		t.Error("extra character has no name")
	}
	for _, part := range []string{"scan_line(&mut name)", "scan_uint(&mut n)", "scan_newline()"} {
		if !strings.Contains(rust, part) {
			t.Errorf("missing %q in %s", part, rust)
		}
	}
}

func TestUnprovedScans(t *testing.T) {
	for _, body := range []string{
		"var n int; fmt.Scan(&n)",
		"var n uint; fmt.Scanln(&n)",
		"var s string; fmt.Scanln(&s,&s)",
		"var n uint; p:=&n; fmt.Scan(p)",
		"var s string; fmt.Scanln(&s);fmt.Println(strings.ToUpper(s))",
		"var s string; fmt.Scanln(&s);n,err:=strconv.Atoi(s);fmt.Println(n,err)",
	} {
		p := checked(t, "package main\nimport (\"fmt\";\"strings\";\"strconv\")\nfunc main(){fmt.Println(strings.ToUpper(\"ascii\"),strconv.Itoa(1));"+body+"}")
		if len(Check(p)) == 0 {
			t.Errorf("unchecked: %s", body)
		}
	}
}

func TestScanCanChangeLoopBound(t *testing.T) {
	p := checked(t, `package main
import "fmt"
func main(){limit:=uint(2);for x:=uint(0);x<limit;x++{fmt.Scan(&limit)}}`)
	out := Emit(p)
	if len(out.Refusals) != 0 {
		t.Fatal(out.Refusals)
	}
	if !strings.Contains(out.Files[0].Rust, "while x < limit") {
		t.Fatal(out.Files[0].Rust)
	}
}
