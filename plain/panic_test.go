package plain

import (
	"strings"
	"testing"
)

func TestPanicsWithItsText(t *testing.T) {
	for _, tc := range []struct{ body, want, why string }{
		{`panic("a {b}")`, `panic!("a {{b}}");`, ""},
		{`panic(fmt.Sprintf("%d of %s",n,name))`, `panic!("{n} of {name}");`, ""},
		{`panic(n)`, `panic!("{n}");`, ""},
		{`_,err:=strconv.Atoi(name);if err!=nil{panic(err)}`, `panic!("{err}");`, ""},
		{`_,err:=os.Open("data");if err!=nil{panic(err)}`, "", "separate check"},
		{`panic(nil)`, "", "it panics with"},
		{`panic([]int{n})`, "", "it panics with"},
		{`panic(1.5)`, "", "it panics with"},
		{`defer panic("late")`, "", "a panic is deferred"},
	} {
		out := Emit(checked(t, "package main\nimport (\"fmt\";\"os\";\"strconv\")\nfunc f(n int,name string){"+tc.body+"}\nfunc main(){fmt.Println(strconv.Itoa(len(os.Args)));f(1,\"x\")}"))
		if tc.why == "" {
			if len(out.Refusals) > 0 || !strings.Contains(rendered(out), tc.want) {
				t.Errorf("%s: %v %s", tc.body, out.Refusals, rendered(out))
			}
			continue
		}
		whys := ""
		for _, r := range out.Refusals {
			whys += r.Reason + "\n"
		}
		if !strings.Contains(whys, tc.why) {
			t.Errorf("%s: %s", tc.body, whys)
		}
	}
}
