package plain

import (
	"regexp"
	"strings"
	"testing"
)

func TestFailureValues(t *testing.T) {
	for _, test := range []struct {
		body string
		ok   bool
	}{
		{`v,err:=strconv.Atoi("45x"); fmt.Println(v,err,errors.Is(err,strconv.ErrSyntax))`, true},
		{`v,err:=strconv.Atoi("4\n"); fmt.Println(v,err,errors.Is(err,strconv.ErrSyntax))`, true},
		{`fmt.Println(errors.Is(errors.New("a"),errors.New("a")))`, true},
		{`var a error; fmt.Println(errors.Is(a,nil))`, true},
		{`fmt.Println(errors.Is(fmt.Errorf("%w %w",nil,nil),nil))`, false},
	} {
		imports := `"fmt";"errors"`
		if strings.Contains(test.body, "strconv.") {
			imports += `;"strconv"`
		}
		p := checked(t, "package main\nimport ("+imports+")\nfunc main(){"+test.body+"}")
		result := Emit(p)
		if (len(result.Files) > 0) != test.ok {
			t.Errorf("%s: %v", test.body, result.Refusals)
		}
	}
}

var marks = regexp.MustCompile(`/\*\x01[^*]*\*/`)

func TestANumberWhoseErrorIsNeverShown(t *testing.T) {
	for code, want := range map[string]string{
		`if n,err:=strconv.Atoi(s);err==nil{fmt.Println(n)}else{fmt.Println("no")}`:    `if let Ok(n) = s.parse::<isize>() { println!("{n}"); } else { println!("no"); }`,
		`n,err:=strconv.Atoi(s);if err!=nil{fmt.Println("no");return};fmt.Println(n)`:  `let Ok(n) = s.parse::<isize>() else { println!("no"); return; } ;`,
		`n,err:=strconv.Atoi(s);if err!=nil{return};n++;fmt.Println(n)`:                `let Ok(mut n) = s.parse::<isize>() else { return; } ;`,
		`n,err:=strconv.Atoi("9");if err!=nil{fmt.Println(n);return};fmt.Println(n)`:   `atoi("9")`,
		`n,err:=strconv.Atoi("9");if err!=nil{fmt.Println(err);return};fmt.Println(n)`: `"9".parse::<isize>()`,
		`if n,err:=strconv.Atoi("9");err==nil{fmt.Println(n)}else{fmt.Println(n)}`:     `atoi("9")`,
	} {
		out := Emit(checked(t, "package main\nimport (\"fmt\";\"strconv\")\nfunc show(s string){"+code+"}\nfunc main(){show(\"4\\n\")}"))
		if len(out.Refusals) > 0 {
			t.Errorf("%s: %v", code, out.Refusals)
			continue
		}
		if text := strings.Join(strings.Fields(marks.ReplaceAllString(rendered(out), "")), " "); !strings.Contains(text, want) {
			t.Errorf("%s: no %s in %s", code, want, text)
		}
	}
}

func TestAtoiWithCauses(t *testing.T) {
	out := Emit(checked(t, `package main
import ("errors";"fmt";"strconv")
func main(){
 for _,s:=range []string{"-9223372036854775809","9223372036854775808x","18446744073709551616x","++1","雪"}{
  n,err:=strconv.Atoi(s)
  fmt.Println(n,err,errors.Is(err,strconv.ErrSyntax),errors.Is(err,strconv.ErrRange))
 }
}`))
	if len(out.Refusals) != 0 {
		t.Fatal(out.Refusals)
	}
	text := rendered(out)
	for _, want := range []string{"PosOverflow => isize::MAX", "NegOverflow => isize::MIN", "digits.parse::<usize>()", "downcast_ref::<std::num::ParseIntError>()", "&invalid_syntax()", "&out_of_range()"} {
		if !strings.Contains(text, want) {
			t.Errorf("missing %s in\n%s", want, text)
		}
	}
	for _, old := range []string{"strconv.Atoi: parsing", "invalid syntax", "value out of range", "Context", "fn wrap("} {
		if strings.Contains(text, old) {
			t.Errorf("%s is in\n%s", old, text)
		}
	}
}

func TestFailureShape(t *testing.T) {
	for _, example := range []struct{ failure, handler, want string }{
		{"0", "continue", "Result<isize, Box<dyn Error>>"},
		{"n", "continue", "Result<isize, Box<dyn Error>>"},
		{"0", "fmt.Println(v);continue", "(isize, Option<Failure>)"},
	} {
		p := checked(t, `package main
import ("fmt"; "errors")
func half(n int)(int,error){
 if n<0{return `+example.failure+`,errors.New("negative")}
 return n/2,nil
}
func main(){
 for _,n:=range []int{2,-1}{
 v,err:=half(n)
 if err!=nil{fmt.Println(err);`+example.handler+`}
 fmt.Println(v)
 }
}`)
		result := Emit(p)
		if len(result.Files) != 1 || !strings.Contains(result.Files[0].Rust, example.want) || strings.Contains(result.Files[0].Rust, "return Ok(") {
			t.Errorf("missing %q: %v", example.want, result.Refusals)
		}
	}
}
