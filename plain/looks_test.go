package plain

import (
	"fmt"
	"go/types"
	"slices"
	"strings"
	"testing"
)

func TestWhatIsOnlyReadIsLent(t *testing.T) {
	for _, test := range []struct{ name, decls, body, want, avoid string }{
		{"text", `func show(s string){fmt.Println(s)}`, `s:=made("a");show(s);show("b");show(s)`, `fn show(s: &str)|show(&s);|show("b")`, "clone"},
		{"text compared and joined", `func check(a,b string) string{if a==b||a==""{return a+b};return b+a}`, `s:=made("a");fmt.Println(check(s,s),s)`, `fn check(a: &str, b: &str) -> String|check(&s, &s)`, "clone"},
		{"text as a map key", `func look(m map[string]int,k string)int{return m[k]}`, `m:=map[string]int{"a":1};k:=made("a");fmt.Println(look(m,k),k)`, `k: &str|get(k)`, "clone"},
		{"text kept", `func keep(s string)int{all:=[]string{s};return len(all)}`, `s:=made("a");fmt.Println(keep(s),s)`, `fn keep(s: String)|keep(s.clone())`, "fn keep(s: &str"},
		{"text changed", `func grow(s string){s+="!";fmt.Println(s)}`, `s:=made("a");grow(s);fmt.Println(s)`, `mut s: String|grow(s.clone())`, "fn grow(s: &str"},
		{"text returned", `func same(s string)string{return s}`, `s:=made("a");fmt.Println(same(s),s)`, `fn same(s: String) -> String`, "fn same(s: &str"},
		{"text written as a key", `func count(k string)int{m:=map[string]int{};m[k]++;return m[k]}`, `fmt.Println(count("a"))`, `k: String`, "k: &str"},
		{"passed along", `func outer(s string){inner(s)};func inner(s string){fmt.Println(s)}`, `s:=made("a");outer(s);fmt.Println(s)`, `fn outer(s: &str)|inner(s);`, "clone"},
		{"passed to one that changes it", `func outer(s string){inner(s)};func inner(s string){s+="!";fmt.Println(s)}`, `outer("a")`, `fn outer(s: String)`, "outer(s: &str"},
		{"a record", `func show(p person){fmt.Println(p.name,p.age)}`, `p:=person{made("a"),1};show(p);show(person{"b",2});fmt.Println(p.age)`, `fn show(p: &Person)|show(&p)`, "clone"},
		{"a record changed", `func older(p person)int{p.age++;return p.age}`, `p:=person{made("a"),1};fmt.Println(older(p),p.age)`, `older(p.clone())`, "p: &Person"},
		{"a receiver", `func (p person) label()string{return p.name+"!"}`, `p:=person{made("a"),1};fmt.Println(p.label(),p.name)`, `fn label(&self)|p.label()`, "p.clone()"},
		{"a receiver Rust would take whole", `func (p person) into()string{return p.name}`, `p:=person{made("a"),1};fmt.Println(p.into(),p.name)`, `fn into(&self)|Person::into(&p)`, "p.clone()"},
		{"a copy of a record with its own clone", `func (p person) clone()person{return person{p.name+"!",0}}`, `for _,p:=range []person{{made("a"),1}}{p.age++;fmt.Println(p.name,p.age)}`, `= Clone::clone(p);`, "p.clone()"},
		{"a receiver changed", `func (p person) older()int{p.age++;return p.age}`, `p:=person{made("a"),1};fmt.Println(p.older(),p.age)`, `mut self|p.clone().older()`, "&self"},
		{"numbers", `func (s spot) sum()int{return s.x+s.y};func far(s spot)bool{return s.x>9}`, `s:=spot{1,2};fmt.Println(s.sum(),far(s))`, `s: Spot|far(s)`, "&Spot"},
		{"trimmed text", ``, `s:=made(" a ");t:=strings.TrimSpace(s);fmt.Println(t,"["+strings.TrimSpace(s)+"]",strings.TrimSpace(s)==t)`, `let t = s.trim().to_string();|+ s.trim() +|s.trim() == t`, "&s.trim()"},
		{"fixed text", `func kind(n int)string{if n>0{return "more"};return "none"}`, `fmt.Println(kind(1),kind(0)+"!",kind(1)=="more");s:=kind(2);s+="?";fmt.Println(s)`, `-> &'static str|"more"|kind(2).to_string()`, `"more".to_string()`},
		{"fixed text passed on", `func kind(n int)string{return other(n)};func other(n int)string{return "a"}`, `fmt.Println(kind(1))`, `fn kind(n: isize) -> &'static str|fn other(n: isize) -> &'static str`, `"a".to_string()`},
		{"text not all fixed", `func kind(s string,n int)string{if n>0{return s+"!"};return "none"}`, `fmt.Println(kind("a",1))`, `-> String`, "static"},
	} {
		t.Run(test.name, func(t *testing.T) {
			out := Emit(checked(t, lookedAt(test.decls, test.body)))
			if len(out.Refusals) > 0 {
				t.Fatal(out.Refusals)
			}
			text := out.Files[0].Rust
			for want := range strings.SplitSeq(test.want, "|") {
				if !strings.Contains(text, want) {
					t.Errorf("want %q in %s", want, text)
				}
			}
			if strings.Contains(text, test.avoid) {
				t.Errorf("unexpected %q in %s", test.avoid, text)
			}
		})
	}
}

func lookedAt(decls, body string) string {
	imports := "import \"fmt\"\n"
	if strings.Contains(body, "strings.") {
		imports += "import \"strings\"\n"
	}
	return "package main\n" + imports + "type person struct{name string;age int}\ntype spot struct{x,y int}\nfunc made(s string)string{return s+\"!\"}\n" + decls + "\nfunc main(){" + body + "}"
}

func TestFunctionsThatCallEachOther(t *testing.T) {
	reads := []string{`func one(s string,n int){if n>0{two(s,n-1)};fmt.Println(s)}`, `func two(s string,n int){if n>0{three(s,n-1)}}`, `func three(s string,n int){if n>0{one(s,n-1);three(s,n-2)}}`}
	changes := slices.Clone(reads)
	changes[1] = `func two(s string,n int){if n>0{three(s,n-1)};s+="!";fmt.Println(s)}`
	for _, test := range []struct {
		name  string
		decls []string
		want  []string
	}{
		{"all only read it", reads, []string{"one", "three", "two"}},
		{"one changes it", changes, nil},
	} {
		for _, order := range [][3]int{{0, 1, 2}, {0, 2, 1}, {1, 0, 2}, {1, 2, 0}, {2, 0, 1}, {2, 1, 0}} {
			t.Run(fmt.Sprint(test.name, order), func(t *testing.T) {
				var decls []string
				for _, i := range order {
					decls = append(decls, test.decls[i])
				}
				p := checked(t, lookedAt(strings.Join(decls, ";"), `one("a",3)`))
				plan := inspect(p)
				plan.reader.lendValues([]*judge{plan})
				var lent []string
				for _, name := range []string{"one", "three", "two"} {
					if plan.lent[p.Types.Scope().Lookup(name).(*types.Func).Signature().Params().At(0)] {
						lent = append(lent, name)
					}
				}
				if !slices.Equal(lent, test.want) {
					t.Errorf("lent to %v, want %v", lent, test.want)
				}
			})
		}
	}
}
