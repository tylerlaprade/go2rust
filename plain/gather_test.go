package plain

import (
	"strings"
	"testing"
)

func TestAnyNumberOfArguments(t *testing.T) {
	for name, test := range map[string]struct{ body, want string }{
		"several":       {`func main(){fmt.Println(sum(1,2,3))}`, `sum(1, &[ 2, 3, ])`},
		"none":          {`func main(){fmt.Println(sum(1))}`, `sum(1, &[])`},
		"a list":        {`func main(){all:=[]int{2,3};fmt.Println(sum(1,all...))}`, `sum(1, &all)`},
		"passed on":     {`func more(rest ...int)int{return sum(0,rest...)};func main(){fmt.Println(more(4))}`, `{ sum(0, rest) }`},
		"the parameter": {`func main(){fmt.Println(sum(1))}`, `rest: &[isize]) -> isize`},
		"text":          {`func words(all ...string){for _,w:=range all{fmt.Println(w)}};func main(){s:="b";words("a",s);fmt.Println(s)}`, `words(&[ "a".to_string(), s.clone(), ]);`},
		"a method":      {`type box struct{n int};func(b box)add(all ...int)int{return b.n+len(all)};func main(){fmt.Println(box{1}.add(2,3))}`, `.add(&[ 2, 3, ])`},
	} {
		t.Run(name, func(t *testing.T) {
			out := Emit(checked(t, "package main\nimport \"fmt\"\nfunc sum(first int,rest ...int)int{for _,n:=range rest{first+=n};return first}\n"+test.body))
			if len(out.Refusals) > 0 {
				t.Fatal(out.Refusals)
			}
			if text := onOneLine(rendered(out)); !strings.Contains(text, test.want) {
				t.Errorf("%s isn't in\n%s", test.want, text)
			}
		})
	}
}

func TestRefusedNumbersOfArguments(t *testing.T) {
	for name, body := range map[string]string{
		"a function kept":    `func f(all ...int)int{return len(all)};func main(){g:=f;fmt.Println(g(1,2))}`,
		"a closure":          `func main(){f:=func(all ...int){fmt.Println(len(all))};f(1,2)}`,
		"one call's results": `func two()(int,int){return 1,2};func f(all ...int)int{return len(all)};func main(){fmt.Println(f(two()))}`,
		"compared with nil":  `func f(all ...int)bool{return all==nil};func main(){fmt.Println(f())}`,
	} {
		t.Run(name, func(t *testing.T) {
			p := checked(t, "package main\nimport \"fmt\"\n"+body)
			if out := Emit(p); len(out.Refusals) == 0 {
				t.Errorf("it isn't refused:\n%s", rendered(out))
			}
		})
	}
}
