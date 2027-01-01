package plain

import (
	"strings"
	"testing"
)

func TestFunctionsCalledAtOnce(t *testing.T) {
	for _, test := range []struct{ name, code, want string }{
		{"no return", `func main(){func(){fmt.Println("a")}()}`, "fn main() { { println!(\"a\"); } }"},
		{"a return", `func f(b bool){func(){if b{return};fmt.Println("a")}();fmt.Println("b")};func main(){f(true)}`, "break 'once_1;"},
		{"a function of text", `func f()string{s:="a";func(){if s=="a"{return};fmt.Println(s)}();return s};func main(){fmt.Println(f())}`, "break 'once_1;"},
		{"a function of fixed text", `func f(n int)string{func(){if n>1{return};fmt.Println(n)}();return "a"};func main(){fmt.Println(f(1))}`, "fn f(n: isize) -> &'static str {"},

		{"a kept function", `func f()string{g:=func(){return};g();return "a"};func main(){fmt.Println(f())}`, ""},
		{"a parameter", `func main(){func(n int){fmt.Println(n)}(1)}`, ""},
		{"a result", `func main(){fmt.Println(func()int{return 1}())}`, ""},
		{"a result nobody reads", `func main(){func()int{fmt.Println();return 1}()}`, ""},
		{"another goroutine", `func main(){go func(){fmt.Println()}()}`, ""},
		{"at the end", `func main(){defer func(){fmt.Println()}()}`, ""},
	} {
		t.Run(test.name, func(t *testing.T) {
			out := Emit(checked(t, `package main;import "fmt";`+test.code))
			if test.want == "" {
				if len(out.Refusals) == 0 {
					t.Fatalf("it isn't refused:\n%s", out.Files[0].Rust)
				}
				return
			}
			if len(out.Refusals) > 0 {
				t.Fatal(out.Refusals)
			}
			if text := onOneLine(out.Files[0].Rust); !strings.Contains(text, test.want) {
				t.Errorf("%s isn't in\n%s", test.want, text)
			}
		})
	}
}
