package plain

import (
	"strings"
	"testing"
)

func TestGoroutines(t *testing.T) {
	const (
		say   = `func say(wg*sync.WaitGroup){defer wg.Done();fmt.Println("said")};`
		rest  = `func rest(wg*sync.WaitGroup){defer wg.Done();time.Sleep(time.Second)};`
		twice = `func main(){var wg sync.WaitGroup;wg.Add(2);go say(&wg);go rest(&wg);wg.Wait()}`
	)
	for _, test := range []struct{ name, code, want string }{
		{"two functions", say + rest + twice, `thread::scope(|scope| { go(scope, say); scope.spawn(rest); });`},
		{"its group is gone", say + rest + twice, `fn say() { println!("said"); }`},
		{"the group made in place", say + `func main(){wg:=sync.WaitGroup{};wg.Add(1);go say(&wg);wg.Wait()}`, `go(scope, say);`},
		{"one added at a time", say + rest + `func main(){var wg sync.WaitGroup;wg.Add(1);go say(&wg);wg.Add(1);go rest(&wg);wg.Wait();fmt.Println()}`, `scope.spawn(rest); }); println!();`},
		{"waited for twice", say + rest + `func main(){var wg sync.WaitGroup;wg.Add(1);go say(&wg);wg.Wait();wg.Add(1);go rest(&wg);wg.Wait()}`, `go(scope, say); }); thread::scope(|scope| { scope.spawn(rest); });`},
		{"an argument", `func say(n int,wg*sync.WaitGroup){defer wg.Done();fmt.Println(n)};func main(){var wg sync.WaitGroup;wg.Add(1);go say(3,&wg);wg.Wait()}`, `go(scope, || say(3));`},
		{"a function in place", `func main(){var wg sync.WaitGroup;sum:=0;wg.Add(1);go func(){defer wg.Done();for i:=range 9{sum+=i}}();wg.Wait();fmt.Println(sum)}`, `scope.spawn(|| { for i in 0..9isize { sum += i; } });`},
		{"a name already used", say + `func main(){scope:=1;var wg sync.WaitGroup;wg.Add(1);go say(&wg);wg.Wait();fmt.Println(scope)}`, `|scope_1|`},
		{"one that sleeps", `func main(){var wg sync.WaitGroup;wg.Add(1);go func(){defer wg.Done();time.Sleep(time.Second)}();wg.Wait()}`, `thread::sleep(Duration::from_secs(1))`},

		{"one that divides", `func main(){var wg sync.WaitGroup;n,sum:=0,0;wg.Add(1);go func(){defer wg.Done();sum=9/n}();wg.Wait();fmt.Println(sum)}`, `go(scope, || {`},
		{"text it builds outside", `func main(){var wg sync.WaitGroup;s:="";wg.Add(1);go func(){defer wg.Done();s=s+"a"+"b"}();wg.Wait();fmt.Println(s)}`, `s = s.clone() + "a" + "b"`},
		{"text it adds outside", `func main(){var wg sync.WaitGroup;s,w:="",fmt.Sprintf("c");wg.Add(1);go func(){defer wg.Done();s+=w+"b"}();wg.Wait();fmt.Println(s)}`, `s += &(w.clone() + "b");`},
		{"text it reads outside", `func main(){var wg sync.WaitGroup;s:=fmt.Sprintf("a");wg.Add(1);go func(){defer wg.Done();t:=s+".b";fmt.Println(t)}();wg.Wait()}`, `s.clone() + ".b"`},
		{"text of its own", `func main(){var wg sync.WaitGroup;wg.Add(1);go func(){defer wg.Done();s:=fmt.Sprintf("a");t:=s+".b";fmt.Println(t)}();wg.Wait()}`, `s + ".b"`},

		{"a package variable", `var n int;func rest(wg*sync.WaitGroup){defer wg.Done();n++};func main(){var wg sync.WaitGroup;wg.Add(2);go rest(&wg);go rest(&wg);wg.Wait()}`, ""},
		{"two that print", say + `func main(){var wg sync.WaitGroup;wg.Add(2);go say(&wg);go say(&wg);wg.Wait()}`, ""},
		{"two that read", `func read(wg*sync.WaitGroup){defer wg.Done();var n int;fmt.Scan(&n)};func main(){var wg sync.WaitGroup;wg.Add(2);go read(&wg);go read(&wg);wg.Wait()}`, ""},
		{"nobody waits", `func say(){fmt.Println("said")};func main(){go say()}`, ""},
		{"too few added", say + rest + `func main(){var wg sync.WaitGroup;wg.Add(1);go say(&wg);go rest(&wg);wg.Wait()}`, ""},
		{"too many added", say + `func main(){var wg sync.WaitGroup;wg.Add(2);go say(&wg);wg.Wait()}`, ""},
		{"something before waiting", say + `func main(){var wg sync.WaitGroup;wg.Add(1);go say(&wg);fmt.Println();wg.Wait()}`, ""},
		{"never done", `func rest(wg*sync.WaitGroup){time.Sleep(time.Second)};func main(){var wg sync.WaitGroup;wg.Add(1);go rest(&wg);wg.Wait()}`, ""},
		{"done at the end", `func rest(wg*sync.WaitGroup){time.Sleep(time.Second);wg.Done()};func main(){var wg sync.WaitGroup;wg.Add(1);go rest(&wg);wg.Wait()}`, ""},
		{"called as well", rest + `func main(){var wg sync.WaitGroup;wg.Add(1);go rest(&wg);wg.Wait();wg.Add(1);rest(&wg)}`, ""},
		{"in a loop", `func main(){var wg sync.WaitGroup;for range 3{wg.Add(1);go func(){defer wg.Done()}()};wg.Wait()}`, ""},
		{"a shared variable", `func main(){var wg sync.WaitGroup;n:=0;wg.Add(2);go func(){defer wg.Done();n++}();go func(){defer wg.Done();n++}();wg.Wait();fmt.Println(n)}`, ""},
		{"a variable read elsewhere", `func main(){var wg sync.WaitGroup;n:=0;wg.Add(2);go func(){defer wg.Done();n++}();go func(){defer wg.Done();if n>0{time.Sleep(1)}}();wg.Wait()}`, ""},
		{"an argument worked out", `func next()int{fmt.Println();return 1};func rest(n int,wg*sync.WaitGroup){defer wg.Done()};func main(){var wg sync.WaitGroup;wg.Add(1);go rest(next(),&wg);wg.Wait()}`, ""},
		{"a list shared", `func main(){var wg sync.WaitGroup;all:=[]int{1};wg.Add(1);go func(){defer wg.Done();all[0]=2}();wg.Wait();fmt.Println(all[0])}`, ""},
		{"a group kept", say + `func main(){var wg sync.WaitGroup;same:=&wg;wg.Add(1);go say(same);wg.Wait()}`, ""},
		{"waited for at the end", say + `func main(){var wg sync.WaitGroup;wg.Add(1);go say(&wg);defer wg.Wait();fmt.Println()}`, ""},
		{"added at the end", say + `func main(){var wg sync.WaitGroup;defer wg.Add(1);go say(&wg);wg.Wait()}`, ""},
		{"done without an end", `func rest(wg*sync.WaitGroup){wg.Done()};func main(){var wg sync.WaitGroup;wg.Add(1);go rest(&wg);wg.Wait()}`, ""},
		{"a mutex", say + `func main(){var mu sync.Mutex;mu.Lock();var wg sync.WaitGroup;wg.Add(1);go say(&wg);wg.Wait();mu.Unlock()}`, ""},
	} {
		t.Run(test.name, func(t *testing.T) {
			imports := ""
			for _, path := range []string{"fmt", "sync", "time"} {
				if strings.Contains(test.code, path+".") {
					imports += `import "` + path + `";`
				}
			}
			out := Emit(checked(t, "package main;"+imports+test.code))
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
