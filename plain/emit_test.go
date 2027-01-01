package plain

import (
	"regexp"
	"strings"
	"testing"
)

func TestPlainSource(t *testing.T) {
	for _, test := range []struct{ body, want string }{
		{"name:=1; fmt.Println(name)", `println!("{name}")`},
		{"n:=2; n<<=1; fmt.Println(n)", "let mut n"},
		{"xs:=[]string{\"one\"}; for _,word:=range xs{fmt.Println(word)}", "for word in &xs"},
		{"for _,s:=range []string{\"one\",\"two\"}{fmt.Println(s)}", `for s in ["one", "two"]`},
		{"list:=[]int{0}; if len(list)>0 {fmt.Println(list[0])}", "if !list.is_empty()"},
		{"xs:=[]int{1};fmt.Println(len(xs)>2)", "xs.len() > 2"},
		{"xs:=[]int{1};fmt.Println(len(xs)-2)", "xs.len() as isize"},
		{"n:=int8(-128); d:=int8(-1); fmt.Println(n/d)", "n.wrapping_div(d)"},
		{"xs:=map[int]int{};fmt.Println(xs[1])", ".get(&1isize).copied().unwrap_or_default()"},
	} {
		t.Run(test.body, func(t *testing.T) {
			p := checked(t, "package main\nimport \"fmt\"\nfunc main(){"+test.body+"}")
			got := Emit(p)
			if len(got.Refusals) > 0 {
				t.Fatal(got.Refusals)
			}
			if text := got.Files[0].Rust; !strings.Contains(text, test.want) {
				t.Errorf("want %q in %s", test.want, text)
			}
		})
	}
}

func TestRefusalReturnsNoPartialFiles(t *testing.T) {
	p := checked(t, `package main
import "regexp"
func main(){regexp.QuoteMeta("a");regexp.QuoteMeta("b")}`)
	result := Emit(p)
	if len(result.Files) != 0 || len(result.Refusals) != 3 || result.Refusals[1].Position.Column >= result.Refusals[2].Position.Column {
		t.Fatalf("%+v", result)
	}
}

func TestConstantNamesSurviveOnlyWhereNeeded(t *testing.T) {
	p := checked(t, `package main
import "fmt"
const format = "<%03d>"
const unused = 4
const width = 12
func main(){s:=fmt.Sprintf(format, width); fmt.Println(s,width); x:=width; fmt.Println(x)}`)
	out := Emit(p)
	if len(out.Refusals) > 0 {
		t.Fatal(out.Refusals)
	}
	rust := out.Files[0].Rust
	if strings.Contains(rust, "const FORMAT") || !strings.Contains(rust, "const UNUSED") || !strings.Contains(rust, "const WIDTH") {
		t.Fatal(rust)
	}
}

func TestPrivateSignatureInMain(t *testing.T) {
	p := checked(t, `package main
type state struct{ N int }
func New() state{return state{N:1}}
func main(){_ = New()}`)
	out := Emit(p)
	if len(out.Refusals) != 0 {
		t.Fatal(out.Refusals)
	}
	if strings.Contains(out.Files[0].Rust, "pub fn new") || !strings.Contains(out.Files[0].Rust, "fn new() -> State") || strings.Contains(out.Files[0].Rust, "non_snake_case") {
		t.Fatal(out.Files[0].Rust)
	}
}

func TestLocalTypeAlias(t *testing.T) {
	p := checked(t, `package main
type small = uint8
func main(){var values [33]small; values[32]++}`)
	out := Emit(p)
	if len(out.Refusals) != 0 {
		t.Fatal(out.Refusals)
	}
	if rust := out.Files[0].Rust; !strings.Contains(rust, "[Small; 33]") || strings.Contains(rust, "dead_code") {
		t.Fatal(rust)
	}
}

func rendered(out Translation) string {
	s := out.Files[0].Rust
	for _, text := range out.Helpers {
		s += "\n" + text
	}
	return s
}

var mark = regexp.MustCompile(`/\*\x01\w+(:\w+)?\*/`)

func onOneLine(rust string) string {
	return strings.Join(strings.Fields(mark.ReplaceAllString(rust, " ")), " ")
}
