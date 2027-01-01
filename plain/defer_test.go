package plain

import (
	"strings"
	"testing"
)

func TestDeferredCalls(t *testing.T) {
	for _, test := range []struct{ name, code, want string }{
		{"a fixed text", `func main(){defer fmt.Println("a");os.Exit(0)}`, `let _guard = defer(|| println!("a"));`},
		{"a number", `func main(){n:=1;defer fmt.Println(n);n++;os.Exit(n)}`, `let _guard = defer(move || println!("{n}"));`},
		{"a text", `func main(){s:="a";defer fmt.Println(s);s+="b";fmt.Println(s);os.Exit(0)}`, "let s = s.clone();"},
		{"a fixed path", `func main(){defer os.Remove("a");fmt.Println()}`, `let _guard = defer(|| drop(remove("a")));`},
		{"a variable with the guard's name", `func main(){_guard:=1;defer fmt.Println("a");os.Exit(_guard)}`, `let _guard1 = defer(|| println!("a"));`},
		{"an argument", `func main(){defer os.Remove(os.Args[1]);fmt.Println()}`, "let path = std::env::args_os().nth(1).unwrap();"},

		{"in a test", `func main(){if len(os.Args)>1{defer fmt.Println("a")}}`, ""},
		{"in a loop", `func main(){for range 2{defer fmt.Println("a")};os.Exit(0)}`, ""},
		{"a function", `func f(){fmt.Println("a")};func main(){defer f();os.Exit(0)}`, ""},
		{"a panic", `func main(){defer panic("a");fmt.Println();os.Exit(0)}`, ""},
		{"standard error", `func main(){defer fmt.Fprintln(os.Stderr,"a")}`, ""},
		{"an element", `func main(){l:=[]int{1};defer fmt.Println(l[0]);l[0]=2;fmt.Println(l);os.Exit(0)}`, ""},
		{"a list", `func main(){l:=[]int{1};defer fmt.Println(l);l[0]=2;os.Exit(0)}`, ""},
		{"a sum", `func main(){n:=1;defer fmt.Println(n+1);n++;os.Exit(n)}`, ""},
		{"a package variable", `var n=1;func main(){defer fmt.Println(n);n++;os.Exit(0)}`, ""},
	} {
		t.Run(test.name, func(t *testing.T) {
			out := Emit(checked(t, `package main;import("fmt";"os");`+test.code))
			if test.want == "" {
				if len(out.Refusals) == 0 {
					t.Fatalf("it isn't refused:\n%s", out.Files[0].Rust)
				}
				return
			}
			if len(out.Refusals) > 0 {
				t.Fatal(out.Refusals)
			}
			if text := out.Files[0].Rust; !strings.Contains(text, test.want) {
				t.Errorf("%s isn't in\n%s", test.want, text)
			}
		})
	}
}
