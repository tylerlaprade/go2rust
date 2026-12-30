package plain

import (
	"strings"
	"testing"
)

func TestFailureValues(t *testing.T) {
	for _, test := range []struct {
		body string
		ok   bool
	}{
		{`v,err:=strconv.Atoi("45x"); fmt.Println(v,err,errors.Is(err,strconv.ErrSyntax))`, true},
		{`v,err:=strconv.Atoi("4\n"); fmt.Println(v,err,errors.Is(err,strconv.ErrSyntax))`, false},
		{`fmt.Println(errors.Is(errors.New("a"),errors.New("a")))`, true},
		{`var a error; fmt.Println(errors.Is(a,nil))`, true},
		{`fmt.Println(errors.Is(fmt.Errorf("%w %w",nil,nil),nil))`, false},
	} {
		imports := `"fmt";"errors"`
		if strings.Contains(test.body, "strconv.") {
			imports += `;"strconv"`
		}
		p := checked(t, "package main\nimport ("+imports+")\nfunc main(){"+test.body+"}")
		result := Emit(p, []string{"example"})
		if (len(result.Files) > 0) != test.ok {
			t.Errorf("%s: %v", test.body, result.Refusals)
		}
	}
}

func TestFailureShape(t *testing.T) {
	for _, example := range []struct{ failure, handler, want string }{
		{"0", "continue", "Result<isize, Failure>"},
		{"n", "continue", "(isize, Option<Failure>)"},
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
		result := Emit(p, []string{"example"})
		if len(result.Files) != 1 || !strings.Contains(result.Files[0].Rust, example.want) || strings.Contains(result.Files[0].Rust, "return Ok(") {
			t.Errorf("missing %q: %v", example.want, result.Refusals)
		}
	}
}
