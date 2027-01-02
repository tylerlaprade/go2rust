package plain

import (
	"strings"
	"testing"
)

func TestAPackageVariableThatNeverChangesIsAStatic(t *testing.T) {
	for _, test := range []struct{ name, decls, body, want string }{
		{"a number", `var size = 3`, `fmt.Println(size)`, `static SIZE: isize = 3;|{SIZE}`},
		{"a sum", `var size = (1+2)*(3+4)`, `fmt.Println(size)`, `static SIZE: isize = (1 + 2) * (3 + 4);`},
		{"a fraction", `var rate = -2.5`, `fmt.Println(rate<1)`, `static RATE: f64 = -2.5;`},
		{"nothing given", `var loud bool;var size int8;var note string`, `fmt.Println(loud,size,note)`, `static LOUD: bool = false;|static SIZE: i8 = 0;|static NOTE: &str = "";`},
		{"text", `var note = "a"`, `s:=note;s+="b";fmt.Println(s,note,note==s)`, `static NOTE: &str = "a";|= NOTE.to_string()|NOTE == s`},
		{"text lent", `var note = "a";func show(s string){fmt.Println(s)}`, `show(note)`, `show(NOTE)`},
		{"a wait", `var pause = 2*time.Second`, `time.Sleep(pause);fmt.Println("done")`, `static PAUSE: Duration = Duration::from_secs(2);|sleep(PAUSE)`},
		{"a list", `var names = []string{"a","b"}`, `for _,n:=range names{fmt.Println(n)};for i:=range names{fmt.Println(names[i])}`, `static NAMES: LazyLock<Vec<String>> = LazyLock::new(|for n in NAMES.iter()|for name in NAMES.iter()`},
		{"a method on a record", `var boss = person{"a",1};func(p person) label() string{return p.name+"!"}`, `fmt.Println(boss.label())`, `BOSS.label()`},
		{"a method on a list", `var words=[]string{"a","b"}`, `fmt.Println(strings.Join(words,"-"))`, `WORDS.join("-")`},
		{"a list passed", `var sizes = []int{1,2};func count(l []int)int{return len(l)}`, `fmt.Println(count(sizes))`, `count(&SIZES)`},
		{"a map", `var ages = map[string]int{"a":1}`, `for k,v:=range ages{fmt.Println(k,v)}`, `static AGES: LazyLock<HashMap<String, isize>>|in AGES.iter()`},
		{"an array", `var table = [2][2]int{{1,2},{3,4}}`, `fmt.Println(table[1][0])`, `static TABLE: [[isize; 2]; 2] = [|TABLE[1][0]`},
		{"an array with gaps", `var table = [3][2]int{1:{1,2}}`, `fmt.Println(table[0][1])`, `static TABLE: [[isize; 2]; 3] = [[0; 2], `},
		{"an empty array", `var table = [3]int{}`, `fmt.Println(table[0])`, `static TABLE: [isize; 3] = [0; 3];`},
		{"a record", `var boss = person{"a",1}`, `b:=boss;b.age++;fmt.Println(b.age,boss.age,boss.name)`, `static BOSS: LazyLock<Person>|= BOSS.clone()`},
		{"nobody can read it", `var _, two = 1, 2`, `fmt.Println(two)`, `static TWO: isize = 2;`},
		{"a record of numbers", `var start = spot{1,2}`, `s:=start;s.x++;fmt.Println(s.x,start.x)`, `static START: Spot = Spot { x: 1, y: 2 };|= START;`},
	} {
		t.Run(test.name, func(t *testing.T) {
			source := lookedAt(test.decls, test.body)
			if strings.Contains(test.decls, "time.") {
				source = strings.Replace(source, "import \"fmt\"", "import \"fmt\"\nimport \"time\"", 1)
			}
			out := Emit(checked(t, source))
			if len(out.Refusals) > 0 {
				t.Fatal(out.Refusals)
			}
			for want := range strings.SplitSeq(test.want, "|") {
				if !strings.Contains(out.Files[0].Rust, want) {
					t.Errorf("want %q in %s", want, out.Files[0].Rust)
				}
			}
		})
	}
}

func TestAPackageVariableThatMayChangeIsRefused(t *testing.T) {
	const changed, unfixed = "a package variable is changed", "a package variable starts in a way no rule covers"
	for _, test := range []struct{ name, decls, body, why string }{
		{"assigned", `var n = 1`, `n=2;fmt.Println(n)`, changed},
		{"assigned among others", `var n = 1`, `m:=3;m,n=n,m;fmt.Println(m,n)`, changed},
		{"counted", `var n = 1`, `n++;fmt.Println(n)`, changed},
		{"added to", `var s = "a"`, `s+="b";fmt.Println(s)`, changed},
		{"changed in brackets", `var n = 1`, `(n)=2;fmt.Println(n)`, changed},
		{"changed in another function", `var n = 1;func set(){n=2}`, `set();fmt.Println(n)`, changed},
		{"an element", `var l = []int{1}`, `l[0]=2;fmt.Println(l[0])`, changed},
		{"an element of a row", `var l = [2][2]int{{1,2},{3,4}}`, `l[1][0]=2;fmt.Println(l[1][0])`, changed},
		{"a field", `var p = person{"a",1}`, `p.age=2;fmt.Println(p.age)`, changed},
		{"a field of an element", `var l = []person{{"a",1}}`, `l[0].age++;fmt.Println(l[0].age)`, changed},
		{"a key", `var m = map[string]int{"a":1}`, `m["b"]=2;fmt.Println(len(m))`, changed},
		{"a key taken out", `var m = map[string]int{"a":1}`, `delete(m,"a");fmt.Println(len(m))`, changed},
		{"appended to", `var l = []int{1}`, `l=append(l,2);fmt.Println(len(l))`, changed},
		{"appended to by a copy", `var l = []int{1}`, `m:=append(l,2);fmt.Println(len(m))`, changed},
		{"its address", `var n = 1`, `p:=&n;*p=2;fmt.Println(n)`, "the address of a package variable is taken"},
		{"the address of an element", `var l = []int{1}`, `p:=&l[0];*p=2;fmt.Println(l[0])`, "the address of a package variable is taken"},
		{"a part", `var l = []int{1,2}`, `m:=l[:1];m[0]=5;fmt.Println(l[0])`, "a part of a package variable is shared"},
		{"a method", `func (p *person) grow(){p.age++};var boss = person{"a",1}`, `boss.grow();fmt.Println(boss.age)`, "a method may change a package variable"},
		{"compared whole", `var boss = person{"a",1}`, `fmt.Println(boss==person{"a",1})`, "a package variable is compared whole"},
		{"shared with a local", `var l = []int{1}`, `m:=l;m[0]=5;fmt.Println(l[0])`, "a package variable's list is shared"},
		{"returned", `var l = []int{1};func all()[]int{return l}`, `m:=all();m[0]=5;fmt.Println(l[0])`, "a list or map is passed, copied or kept"},
		{"changed by a function it is passed to", `var l = []int{1};func set(m []int){m[0]=5}`, `set(l);fmt.Println(l[0])`, "a borrowed list is changed"},
		{"a row changed in a loop", `var l = [][]int{{1}}`, `for _,r:=range l{r[0]=5};fmt.Println(l[0][0])`, "a borrowed list is changed"},
		{"started by two calls", `var s = made("a")+made("b")`, `fmt.Println(s)`, unfixed},
		{"started by a call beside a variable", `var n = "a";var l = []string{n,made("a")}`, `fmt.Println(l[0])`, unfixed},
		{"two started by one call", `func two()(int,int){return 1,2};var n,m = two()`, `fmt.Println(n,m)`, unfixed},
		{"started by a method", `var p = person{"a",1};func (p person) older()int{return p.age+1};var n = p.older()`, `fmt.Println(n)`, unfixed},
		{"holding pointers", `type link struct{n int;next *link};var l = []link{{n:1}}`, `fmt.Println(l[0].n)`, unfixed},
		{"holding records that are shared elsewhere", `var l = []person{{"a",1}}`, `b:=&person{"b",2};all:=[]*person{b};all[0].age++;fmt.Println(l[0].age,b.age)`, unfixed},
		{"started by a call that nobody reads", `var _ = made("a")`, `fmt.Println(1)`, unfixed},
	} {
		t.Run(test.name, func(t *testing.T) {
			out := Emit(checked(t, lookedAt(test.decls, test.body)))
			for _, r := range out.Refusals {
				if r.Reason == test.why {
					return
				}
			}
			t.Errorf("want %q, got %v", test.why, out.Refusals)
		})
	}
}

func TestAPackageVariableThatIsWorkedOutStartsInGosOrder(t *testing.T) {
	for _, test := range []struct{ name, decls, body, want string }{
		{"by a call", `var s = made("a")`, `fmt.Println(s,len(s))`, `static S: LazyLock<String> = LazyLock::new(|LazyLock::force(&S);|*S|S.len()`},
		{"by a call as a map's key", `var s = made("a")`, `m:=map[string]int{"a":1};fmt.Println(m[s])`, `.get(S.as_str())`},
		{"from a later one", `func up(n int)int{return n+1};var b = up(a);var a = up(1)`, `fmt.Println(a,b)`, `LazyLock::force(&A);|LazyLock::force(&B);`},
		{"by a call as a key to delete", `func up(n int)int{return n+1};var n = up(1)`, `m:=map[int]int{2:1};delete(m,n);fmt.Println(len(m))`, `LazyLock::force(&N);|m.remove(&*N);`},
		{"by an index", `var l = []int{1,2};var n = l[1]`, `fmt.Println(n)`, `LazyLock::force(&N);`},
		{"by a division", `var d = 0;var n = 1/d`, `fmt.Println(n)`, `LazyLock::force(&N);`},
		{"a record with parts left out", `var p = spot{x:1}`, `fmt.Println(p.y)`, `static P: LazyLock<Spot> = |P.y`},
	} {
		t.Run(test.name, func(t *testing.T) {
			out := Emit(checked(t, lookedAt(test.decls, test.body)))
			if len(out.Refusals) > 0 {
				t.Fatal(out.Refusals)
			}
			text, at := unmarked(out.Files[0].Rust), 0
			for want := range strings.SplitSeq(test.want, "|") {
				next := strings.Index(text[at:], want)
				if next < 0 {
					t.Fatalf("want %q after the rest in %s", want, text)
				}
				at += next
			}
		})
	}
}

func TestAPackageVariableThatCannotGoWrongStartsWhenItIsRead(t *testing.T) {
	out := Emit(checked(t, lookedAt(`var a = "a";var b = a+"b";var l = []string{a,b}`, `fmt.Println(b,l[0])`)))
	if len(out.Refusals) > 0 || strings.Contains(out.Files[0].Rust, "force") {
		t.Errorf("got %v, %v", out.Refusals, out.Files)
	}
}
