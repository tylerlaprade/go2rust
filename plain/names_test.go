package plain

import (
	"go/ast"
	"strings"
	"testing"
)

func translated(t *testing.T, code string) string {
	t.Helper()
	out := Emit(checked(t, "package main\nimport \"fmt\"\n"+code))
	if len(out.Refusals) > 0 {
		t.Fatalf("%s: %v", code, out.Refusals)
	}
	return out.Files[0].Rust
}

func TestNamesThatRustWouldWriteAsOneStayApart(t *testing.T) {
	for what, c := range map[string]struct{ code, want string }{
		"two functions":                           {`func get() int { return 1 }; func Get() int { return 2 }; func main() { fmt.Println(Get(), get()) }`, "get(), get_()"},
		"three functions":                         {`func getURL() int { return 1 }; func GetURL() int { return 2 }; func getUrl() int { return 3 }; func main() { fmt.Println(getUrl(), getURL(), GetURL()) }`, "get_url__(), get_url_(), get_url()"},
		"two types":                               {`type point struct{ X int }; type Point struct{ X int }; func main() { a, b := Point{1}, point{2}; fmt.Println(a.X, b.X) }`, "Point_ { x: 2"},
		"two constants":                           {`const maxSize, MaxSize = 1, 2; func f(n int) { switch n { case maxSize: fmt.Println(1); case MaxSize: fmt.Println(2) } }; func main() { f(1) }`, "MAX_SIZE_ =>"},
		"two methods":                             {`type T struct{ n int }; func (t T) load() int { return 1 }; func (t T) Load() int { return 2 }; func main() { t := T{1}; fmt.Println(t.Load(), t.load()) }`, "t.load(), t.load_()"},
		"two fields":                              {`type T struct{ n, N int }; func main() { t := T{1, 2}; fmt.Println(t.N, t.n) }`, "t.n, t.n_"},
		"a local over a local":                    {`func main() { userID := 1; { userId := 2; fmt.Println(userID, userId) } }`, "{user_id} {user_id_}"},
		"a later local of the same block":         {`func main() { userID := 1; userId := 2; fmt.Println(userID, userId) }`, "{user_id} {user_id_}"},
		"a local over a parameter":                {`func f(userID int) { for userId := 0; userId < 2; userId++ { fmt.Println(userID, userId) } }; func main() { f(1) }`, "for user_id_ in"},
		"a local over a function":                 {`func Next() int { return 1 }; func main() { next := 5; fmt.Println(next, Next()) }`, "{next_} {}\", next()"},
		"a local type over the package's":         {`type Point struct{ X int }; func main() { type point struct{ X int }; a, b := Point{1}, point{2}; fmt.Println(a.X, b.X) }`, "Point_ { x: 2"},
		"the program's start and a function":      {`func Main() int { return 1 }; func main() { fmt.Println(Main()) }`, "main_()"},
		"a constant below a use of the package's": {`const Size = 1; func main() { n := 1; switch n { case Size: fmt.Println(1) }; const size = 2; switch n { case size: fmt.Println(2) } }`, "== SIZE_ {"},
		"a constant below a use of its own name":  {`const size = 1; func main() { n := 1; switch n { case size: fmt.Println(1) }; const size = 2; switch n { case size: fmt.Println(2) } }`, "== SIZE_ {"},
		"a keyword":                               {`func Match() int { return 1 }; func match() int { return 2 }; func main() { fmt.Println(Match(), match()) }`, "r#match(), match_()"},
		"a name Rust can't quote":                 {`func Self() int { return 1 }; func self() int { return 2 }; func main() { fmt.Println(Self(), self()) }`, "self_(), self__()"},
	} {
		if rust := translated(t, c.code); !strings.Contains(strings.Join(strings.Fields(rust), " "), c.want) {
			t.Errorf("%s: no %s in\n%s", what, c.want, rust)
		}
	}
}

func TestNamesThatOnlyLookAlikeStand(t *testing.T) {
	for what, code := range map[string]string{
		"a local named as a constant":        `const limit = 3; func f(limit int) int { return limit }; func main() { fmt.Println(f(1), limit) }`,
		"Go's own shadowing":                 `func main() { n := 1; { n := 2; fmt.Println(n) }; fmt.Println(n) }`,
		"names that are never both in reach": `func main() { { userID := 1; fmt.Println(userID) }; { userId := 2; fmt.Println(userId) } }`,
		"a field and a method":               `type T struct{ n int }; func (t T) N() int { return t.n }; func main() { t := T{1}; fmt.Println(t.N(), t.n) }`,
		"a receiver over a function":         `type T struct{ n int }; func Next() int { return 1 }; func (next T) sum() int { return next.n + Next() }; func main() { fmt.Println(T{1}.sum()) }`,
		"a local under a receiver":           `type T struct{ n int }; func (t T) sum() int { T := 2; return t.n + T }; func main() { fmt.Println(T{1}.sum()) }`,
		"a type and a function":              `type point struct{ X int }; func Point() int { return 1 }; func main() { p := point{2}; fmt.Println(p.X, Point()) }`,
		"a local whose value uses the other": `func Next() int { return 1 }; func main() { next := Next(); fmt.Println(next) }`,
	} {
		if rust := translated(t, code); strings.Contains(rust, "_ ") || strings.Contains(rust, "_:") || strings.Contains(rust, "_(") {
			t.Errorf("%s: a name was changed in\n%s", what, rust)
		}
	}
}

func TestAClashIsSettledTheSameWhateverTheFiles(t *testing.T) {
	const common = "package main\nimport \"fmt\"\nfunc main() { fmt.Println(load()) }\n"
	first, second := "package main\nfunc load() int { return 1 }\n", "package main\nfunc Load() int { return 2 }\n"
	for _, c := range []struct {
		files []string
		want  string
	}{
		{[]string{common, first, second}, "load_()"},
		{[]string{common, second, first}, "load_()"},
		{[]string{second, first, common}, "load_()"},
		{[]string{common, first}, "load()"},
	} {
		out := Emit(checked(t, c.files...))
		if len(out.Refusals) > 0 {
			t.Fatal(out.Refusals)
		}
		var rust strings.Builder
		for _, f := range out.Files {
			rust.WriteString(f.Rust)
		}
		if !strings.Contains(rust.String(), "println!(\"{}\", "+c.want+")") {
			t.Errorf("no %s in\n%s", c.want, rust.String())
		}
	}
}

func TestLabelsStayApart(t *testing.T) {
	for _, c := range []struct{ code, want string }{
		{`outerLoop: for i := 0; i < 3; i++ { for { continue outerLoop } }`, "continue 'outer_loop;"},
		{`Loop: for { for { break Loop } }`, "break 'loop_;"},
		{`outerLoop: for { OuterLoop: for { for { if true { break outerLoop }; break OuterLoop } } }`, "break 'outerLoop;"},
		{`outerLoop: for { OuterLoop: for { for { if true { break outerLoop }; break OuterLoop } } }`, "break 'OuterLoop;"},
	} {
		out := Emit(checked(t, "package main\nfunc main() { "+c.code+" }"))
		if len(out.Refusals) > 0 {
			t.Fatal(out.Refusals)
		}
		if rust := out.Files[0].Rust; !strings.Contains(rust, c.want) {
			t.Errorf("missing %s in %s", c.want, rust)
		}
	}
}

func TestLoopNamesComeFromTheList(t *testing.T) {
	for _, test := range []struct{ setup, list, element string }{
		{"", "grid", "item"},
		{"", "rows", "row"},
		{"", "deviceIDs", "device_id"},
		{"item:=1;fmt.Println(item);", "grid", "element"},
		{"type bag struct{ Item int };b:=bag{};fmt.Println(b.Item);", "grid", "element"},
		{"item,element,entry:=1,2,3;fmt.Println(item,element,entry);", "grid", "item1"},
	} {
		code := `func main(){` + test.setup + test.list + `:=[]int{1,2};for i:=range ` + test.list + `{fmt.Println(` + test.list + `[i])}}`
		if rust := onOneLine(translated(t, code)); !strings.Contains(rust, "for &"+test.element+" in &"+snakeCase(test.list)) {
			t.Errorf("%s: %s", test.element, rust)
		}
	}
}

func TestGeneratedNamesStayApart(t *testing.T) {
	out := translated(t, `func item()int{return 3};func main(){grid:=[]int{1};for i:=range grid{fmt.Println(item(),grid[i])}}`)
	if !strings.Contains(out, "for &element in &grid") {
		t.Fatal(out)
	}
}

func TestKeyedValuesStayInlineInOrder(t *testing.T) {
	rust := translated(t, `func n()int{return 3};func main(){v:=[]int{2:n()};fmt.Println(v[2])}`)
	if strings.Contains(rust, "let element") {
		t.Error(rust)
	}
}

func TestTemporaryNamesRespectTheProgram(t *testing.T) {
	words := strings.Fields("share chunk_size width part section batch chunk rows portion item element entry row start offset scope group workers key lookup value result saved cell slot index position tag choice line input text path saved_path file_name error cause failure message details guard locked once block record _guard _deferred")
	for _, word := range words {
		t.Run(word, func(t *testing.T) {
			for _, sample := range []struct{ where, code string }{
				{"variable", "func main(){" + word + ":=1;println(" + word + ")}"},
				{"field", "type box struct{" + word + " int};func main(){b:=box{};println(b." + word + ")}"},
				{"function", "func " + word + "()int{return 1};func main(){println(" + word + "())}"},
				{"module", "func main(){}"},
			} {
				p := checked(t, "package main;"+sample.code)
				j := inspect(p)
				if sample.where == "module" {
					j.local = map[string]string{"example.org/module": word}
				}
				e := writer{judge: j}
				e.reserveNames(p.Syntax[0].Decls[len(p.Syntax[0].Decls)-1].(*ast.FuncDecl))
				if got := e.temp(word, "alternative"); got != "alternative" {
					t.Errorf("%s %s was hidden by %s", sample.where, word, got)
				}
			}
		})
	}
}

func TestOneUseOfTheChunkSizeNeedsNoLocal(t *testing.T) {
	out := Emit(checked(t, `package main
import "sync"
func main(){n:=2;values:=make([]int,n);var wg sync.WaitGroup;wg.Add(n);for i:=range n{go func(){defer wg.Done();values[i]=7}()};wg.Wait();println(values[0])}`))
	if len(out.Refusals) > 0 {
		t.Fatal(out.Refusals)
	}
	if text := onOneLine(rendered(out)); !strings.Contains(text, "for chunk in values.chunks_mut(values.len()") || strings.Contains(text, "let share") || strings.Contains(text, ".enumerate()") {
		t.Error(text)
	}
}

func TestNumericStemIsNotARustBinding(t *testing.T) {
	rust := translated(t, `func main(){_2rows:=[]int{1};for i:=range _2rows{fmt.Println(_2rows[i])}}`)
	if strings.Contains(rust, "for &2row ") {
		t.Error(rust)
	}
}

func TestPathNameDoesNotBecomeTheError(t *testing.T) {
	writes(t, `func main(){error:="out";if err:=os.Remove(error);err!=nil{fmt.Println(err)}}`, `map_err(|cause| file_error("remove", &error, &cause))`)
	writes(t, `func main(){path:="out";defer os.Remove(path);fmt.Println(path)}`, "let saved_path =")
}
