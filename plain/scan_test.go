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
	for _, part := range []string{"scan_line(&mut name)", "scan_uint(&mut n)", "let _ = go_input::scan_line_like_go(&mut []);"} {
		if !strings.Contains(rust, part) {
			t.Errorf("missing %q in %s", part, rust)
		}
	}
}

func TestWaitingForEnterWritesNoReader(t *testing.T) {
	out := Emit(checked(t, `package main
import "fmt"
func main(){fmt.Println("press Enter");fmt.Scanln()}`))
	if len(out.Refusals) != 0 {
		t.Fatal(out.Refusals)
	}
	if !out.GoInput || len(out.Helpers) != 0 || !strings.Contains(out.Files[0].Rust, "let _ = go_input::scan_line_like_go(&mut []);") {
		t.Errorf("go_input %t, helpers %v, %s", out.GoInput, out.Helpers, out.Files[0].Rust)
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
