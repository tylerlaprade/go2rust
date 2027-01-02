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
	if len(out.Helpers) != 0 {
		t.Errorf("input is read by %v", out.Helpers)
	}
	for _, part := range []string{"let mut name = String::new();", "if let Err(err) = go_input::scan_line_like_go(&mut [&mut name]) {", "let mut n: usize = 0;", "go_input::scan_like_go(&mut [&mut n]);", "go_input::scan_line_like_go(&mut []);"} {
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
	if !out.GoInput || len(out.Helpers) != 0 || !strings.Contains(out.Files[0].Rust, "go_input::scan_line_like_go(&mut []);") {
		t.Errorf("go_input %t, helpers %v, %s", out.GoInput, out.Helpers, out.Files[0].Rust)
	}
}

func TestUnprovedScans(t *testing.T) {
	for _, body := range []string{
		"var c complex64; fmt.Scan(&c)",
		"var list [2]int; fmt.Scan(&list[0])",
		"var n int; p:=&n; fmt.Scan(&n); fmt.Println(*p)",
		"var s string; fmt.Scanln(&s,&s)",
		"var n uint; p:=&n; fmt.Scan(p)",
		"var s string; fmt.Scanln(&s);fmt.Println(strings.ToUpper(s))",
	} {
		p := checked(t, "package main\nimport (\"fmt\";\"strings\";\"strconv\")\nfunc main(){fmt.Println(strings.ToUpper(\"ascii\"),strconv.Itoa(1));"+body+"}")
		if len(Check(p)) == 0 {
			t.Errorf("unchecked: %s", body)
		}
	}
}

func TestAtoiAfterScan(t *testing.T) {
	out := Emit(checked(t, `package main
import ("fmt";"strconv")
func main(){var s string;fmt.Scanln(&s);n,err:=strconv.Atoi(s);fmt.Println(n,err)}`))
	if len(out.Refusals) != 0 {
		t.Fatal(out.Refusals)
	}
}

func TestScannedNumbersKeepTheirTypes(t *testing.T) {
	out := Emit(checked(t, `package main
import "fmt"
func main(){
 var n int
 var small int8
 var ratio float64
 var sure bool
 count,err:=fmt.Scan(&n,&small,&ratio,&sure)
 fmt.Println(count,err,n<0,small,ratio>1,sure)
}`))
	if len(out.Refusals) != 0 {
		t.Fatal(out.Refusals)
	}
	rust := out.Files[0].Rust
	for _, want := range []string{"let mut n: isize = 0", "let mut small: i8 = 0", "let mut ratio: f64 = 0", "let mut sure = false", "let (count, err) = scan_result(go_input::scan_like_go(&mut [&mut n, &mut small, &mut ratio, &mut sure]));"} {
		if !strings.Contains(rust, want) {
			t.Errorf("missing %q in %s", want, rust)
		}
	}
}

func TestScannedNumbersTakeTheirTypeFromTheReturn(t *testing.T) {
	for _, tc := range []struct{ body, want string }{
		{"for{if _,err:=fmt.Scan(&n);err!=nil{continue};if n>most{fmt.Println(n)}else{break}};return n", "let mut n = 0;"},
		{"fmt.Scan(&n);n=n+1;return n", "let mut n: usize = 0;"},
		{"fmt.Scan(&n);fmt.Println(n);return most", "let mut n: usize = 0;"},
	} {
		out := Emit(checked(t, `package main
import "fmt"
func ask(most uint)uint{var n uint;`+tc.body+`}
func main(){fmt.Println(ask(9))}`))
		if len(out.Refusals) != 0 {
			t.Fatal(out.Refusals)
		}
		if got := out.Files[0].Rust; !strings.Contains(got, tc.want) {
			t.Errorf("missing %q in %s", tc.want, got)
		}
	}
}

func TestScanErrorsAreNotStrconvErrors(t *testing.T) {
	for _, tc := range []struct {
		body    string
		refused bool
	}{
		{"_,err:=fmt.Scan(&n);fmt.Println(errors.Is(err,strconv.ErrRange))", true},
		{"fmt.Scan(&n);_,err:=strconv.Atoi(\"x\");fmt.Println(errors.Is(err,strconv.ErrRange))", false},
	} {
		out := Emit(checked(t, `package main
import ("errors";"fmt";"strconv")
func main(){var n uint;`+tc.body+`}`))
		if refused := len(out.Refusals) != 0; refused != tc.refused {
			t.Errorf("%s: %v", tc.body, out.Refusals)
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
