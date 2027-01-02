package plain

import (
	"strings"
	"testing"
)

func logged(imports, settings, body string) string {
	return "package main\nimport (\"log\"" + imports + ")\nconst name=\"tea\"\nconst last=\"tea\\n\"\nfunc say(s string){log.Println(s)}\nfunc main(){" + settings + ";n:=2;_=n;s:=\"a\";_=s;say(s);" + body + "}"
}

func TestLogWithoutTheTime(t *testing.T) {
	for code, want := range map[string]string{
		`log.Println("open")`:                 `log("open");`,
		`log.Println("open",n)`:               `log(&format!("open {n}"));`,
		`log.Println(s)`:                      `log(&s);`,
		`log.Println(name)`:                   `log(NAME);`,
		`log.Println(s,"\n")`:                 `log(&format!("{s} \n"));`,
		`log.Println()`:                       `log("");`,
		`log.Print("open\n")`:                 `log("open");`,
		`log.Print("{open}")`:                 `log("{open}");`,
		`log.Print(n,n,"a",n)`:                `log(&format!("{n} {n}a{n}"));`,
		`log.Print(s)`:                        `log_message(&s);`,
		`log.Print(s+"!");log.Print(s)`:       `log_message(&(s.clone() + "!"));`,
		`log.Print("a",s)`:                    `log_message(&format!("a{s}"));`,
		`log.Print(last)`:                     `log_message(LAST);`,
		`log.Printf("at %d\n",n)`:             `log(&format!("at {n}"));`,
		`log.Printf("%s",s)`:                  `log_message(&s);`,
		`log.Printf("%s!",s)`:                 `log(&format!("{s}!"));`,
		`log.Printf("%s%d",s,n)`:              `log(&format!("{s}{n}"));`,
		`log.Fatal("gone")`:                   `log("gone"); process::exit(1);`,
		`log.Panic("gone")`:                   `log("gone"); panic!("gone");`,
		`log.Panicln("gone")`:                 `log("gone"); panic!("gone\n");`,
		`log.Panicf("gone %d",n)`:             `let message = format!("gone {n}"); log(&message); panic!("{message}");`,
		`log.Panic(strings.TrimSpace(s))`:     `let message = s.trim(); log_message(message); panic!("{message}");`,
		`log.Panic(strings.TrimSpace(s+"b"))`: `.trim().to_string(); log_message(&message); panic!("{message}");`,
		`log.Panicf("%s",strings.TrimSpace(strings.TrimSpace(strings.ToUpper("b")+s)))`: `.trim().to_string(); log_message(&message); panic!("{message}");`,
		`log.Panic(s)`:                        `let message = &s; log_message(message); panic!("{message}");`,
		`message:=1;log.Panicf("%d",message)`: `panic!("{text}");`,
	} {
		out := Emit(checked(t, logged(`;"strings"`, "log.SetFlags(0);_=strings.TrimSpace(\"a\")", code)))
		if len(out.Refusals) > 0 {
			t.Errorf("%s: %v", code, out.Refusals)
		} else if text := onOneLine(out.Files[0].Rust); !strings.Contains(text, want) {
			t.Errorf("%s: missing %s: %s", code, want, text)
		} else if !strings.Contains(text, "fn say(s: &str)") {
			t.Errorf("%s: say keeps its text: %s", code, text)
		}
	}
}

func TestLogPrefix(t *testing.T) {
	for settings, want := range map[string]string{
		`log.SetFlags(0)`:                                           `format!("{text}\n")`,
		`log.SetFlags(0);log.SetPrefix("{a}: ")`:                    `format!("{{a}}: {text}\n")`,
		`log.SetPrefix("a: ");log.SetFlags(0)`:                      `format!("a: {text}\n")`,
		`log.SetPrefix("a: ");log.SetFlags(0);log.SetPrefix("b: ")`: `format!("b: {text}\n")`,
	} {
		out := Emit(checked(t, logged("", settings, `log.Print("x")`)))
		if len(out.Refusals) > 0 {
			t.Errorf("%s: %v", settings, out.Refusals)
		} else if text := rendered(out); !strings.Contains(text, want) {
			t.Errorf("%s: missing %s: %s", settings, want, text)
		}
	}
}

func TestLogThatIsRefused(t *testing.T) {

	for _, test := range []struct{ imports, settings, body, want string }{
		{"", `log.SetFlags(log.LstdFlags)`, ``, "log prints more than the text"},
		{"", `log.SetFlags(log.Lshortfile)`, ``, "log prints more than the text"},
		{"", `log.SetFlags(0);log.SetPrefix("a\n")`, ``, "log's prefix ends a line"},
		{"", `log.SetFlags(0);log.SetPrefix(string(rune(len("a"))))`, ``, ""},
		{"", `m:=1;_=m;log.SetFlags(0)`, ``, "log is changed after main has started"},
		{"", `log.SetFlags(0)`, `log.SetPrefix("b: ")`, "log is changed after main has started"},
		{"", `log.SetFlags(0)`, `log.SetFlags(3)`, "log is changed after main has started"},
		{"", `log.SetFlags(0)`, `f:=log.Println;f("x")`, ""},
		{"", `log.SetFlags(0)`, `log.Default().Println("x")`, ""},
		{"", `log.SetFlags(0)`, `_=log.Prefix()`, "it uses log.Prefix"},
		{"", `log.SetFlags(0)`, `log.Println([]int{1})`, "it prints a []int"},
		{"", `log.SetFlags(0)`, `log.Printf("%x",n)`, "no rule covers its pattern"},
		{"", `log.SetFlags(0)`, `defer log.Println("x")`, "the deferred call may panic"},
		{`;"os"`, `log.SetFlags(0)`, `log.SetOutput(os.Stdout)`, "it uses log.SetOutput"},
		{`;"os"`, `log.SetFlags(0)`, `l:=log.New(os.Stderr,"",0);l.Println("x")`, "it uses log.New"},
		{`;"os"`, `log.SetFlags(0)`, `if len(os.Args)!=2{log.Fatal("x")};file,err:=os.Open(os.Args[1]);if err!=nil{log.Panic(err)};defer file.Close()`, "file text may contain bytes outside UTF-8 here"},
	} {
		out := Emit(checked(t, logged(test.imports, test.settings, test.body)))
		var whys []string
		for _, r := range out.Refusals {
			whys = append(whys, r.Reason)
		}
		if all := strings.Join(whys, "; "); len(whys) == 0 || !strings.Contains(all, test.want) {
			t.Errorf("%s;%s: refused for %q, not %q", test.settings, test.body, all, test.want)
		}
	}
}

func TestLogBeforeMainIsRefused(t *testing.T) {
	for _, decl := range []string{
		`func init(){log.Println("x")}`,
		`func early() int {log.Println("x");return 1};var v=early()`,
		`var _=func() int {log.Println("x");return 1}()`,
	} {
		if out := Emit(checked(t, "package main\nimport \"log\"\n"+decl+"\nfunc main(){log.SetFlags(0)}")); len(out.Refusals) == 0 {
			t.Errorf("accepted %s", decl)
		}
	}
}

func TestHelpersNamedLikeTheProgramsOwn(t *testing.T) {
	out := Emit(checked(t, "package main\nimport l \"log\"\nfunc main(){l.SetFlags(0);l.Print(\"x\");show()}", "package main\nfunc log(){}\nfunc show(){log()}"))
	if len(out.Refusals) > 0 {
		t.Fatal(out.Refusals)
	}
	if text := onOneLine(out.Files[0].Rust); !strings.Contains(text, `helpers::log("x");`) {
		t.Error(text)
	}
}

func TestDefaultLogClock(t *testing.T) {
	for _, tc := range []struct {
		body  string
		timed bool
	}{
		{`log.Println("line")`, true},
		{`log.Fatal("missing")`, true},
		{`log.SetPrefix("{app} ");log.Printf("path %s","tmp")`, true},
		{`log.SetFlags(0);log.Printf("path %s","tmp")`, false},
		{`log.SetPrefix("name")`, false},
	} {
		out := Emit(checked(t, "package main;import \"log\";func main(){"+tc.body+"}"))
		if len(out.Refusals) != 0 {
			t.Errorf("%s: %v", tc.body, out.Refusals)
			continue
		}
		if rust := rendered(out); out.LocalTime != tc.timed || strings.Contains(rust, "chrono::Local::now()") != tc.timed {
			t.Errorf("%s: %s", tc.body, rust)
		}
	}
}
