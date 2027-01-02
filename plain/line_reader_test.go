package plain

import (
	"strings"
	"testing"
)

func typedLines(body string) string {
	return "package main\nimport (\"bufio\";\"fmt\";\"os\";\"strconv\";\"strings\")\nfunc main(){r:=bufio.NewReader(os.Stdin);" + body + ";fmt.Println(strings.Contains(\"a\",\"b\"));if _,err:=strconv.Atoi(\"1\");err!=nil{return}}"
}

func TestReadsTypedLines(t *testing.T) {
	for body, wants := range map[string][]string{
		`s,_:=r.ReadString('\n');s=strings.TrimSpace(s);fmt.Println(s=="y")`:                      {"let mut r = LineReader::default();", "let mut s = r.read_line();", "s = s.trim().to_string();"},
		`s,_:=r.ReadString('\n');fmt.Println(strings.TrimSpace(s)=="y",strings.HasPrefix(s,"n"))`: {"let s = r.read_line();", `s.trim() == "y"`},
		`var s string;s,_=r.ReadString('\n');fmt.Println(s!="")`:                                  {"s = r.read_line();"},
		`_,_=r.ReadString('\n')`: {"; r.read_line();"},
		`r.ReadString('\n')`:     {"; r.read_line();"},
		`s,_:=r.ReadString(10);if n,err:=strconv.Atoi(strings.TrimSpace(s));err==nil{fmt.Println(n)}`: {"if let Ok(n) = s.trim().parse::<isize>()"},
		`other:=bufio.NewReader(os.Stdin);r.ReadString('\n');other.ReadString('\n')`:                  {"r.read_line();", "other.read_line();"},
	} {
		text := marks.ReplaceAllString(oneLine(t, typedLines(body)), "")
		text = strings.Join(strings.Fields(text), " ")
		for _, want := range append(wants, "fn read_line(&mut self) -> String", "fn standard_input()") {
			if !strings.Contains(text, want) {
				t.Errorf("%s: no %s in %s", body, want, text)
			}
		}
	}
}

func TestTypedLinesThatCouldDiffer(t *testing.T) {
	for body, why := range map[string]string{
		`s,_:=r.ReadString('\n');fmt.Println(s)`:                                                                              "outside UTF-8",
		`s,_:=r.ReadString('\n');fmt.Println(len(s))`:                                                                         "outside UTF-8",
		`s,_:=r.ReadString('\n');u:=strings.TrimSpace(s);fmt.Print(u)`:                                                        "outside UTF-8",
		`s,_:=r.ReadString('\n');fmt.Println(s=="\ufffd")`:                                                                    "outside UTF-8",
		`s,_:=r.ReadString('\n');u,_:=r.ReadString('\n');fmt.Println(s==u)`:                                                   "outside UTF-8",
		`s,_:=r.ReadString('\n');n,err:=strconv.Atoi(s);fmt.Println(n,err)`:                                                   "outside UTF-8",
		`s,_:=r.ReadString('\n');p:=&s;fmt.Println(*p=="y")`:                                                                  "outside UTF-8",
		`s,err:=r.ReadString('\n');fmt.Println(s=="y",err)`:                                                                   "whether a line was read",
		`s,_:=r.ReadString(' ');fmt.Println(s=="y")`:                                                                          "end of a line",
		`r=bufio.NewReader(os.Stdin);r.ReadString('\n')`:                                                                      "its own local variable",
		`r.ReadString('\n');f,err:=os.Open("a");if err!=nil{return};defer f.Close();q:=bufio.NewReader(f);q.ReadString('\n')`: "a reader needs standard input",
		`q:=r;q.ReadString('\n')`:                                                                                             "no rule covers the type *bufio.Reader",
		`fmt.Println(r.Buffered())`:                                                                                           "it uses bufio.Reader.Buffered",
	} {
		if whys := strings.Join(Check(checked(t, typedLines(body))), "\n"); !strings.Contains(whys, why) {
			t.Errorf("%s: no %q in %s", body, why, whys)
		}
	}
}

func TestATypedLineIsNotAResult(t *testing.T) {
	whys := Check(checked(t, "package main\nimport (\"bufio\";\"fmt\";\"os\")\nvar kept string\nfunc ask()(s string){r:=bufio.NewReader(os.Stdin);s,_=r.ReadString('\\n');return}\nfunc main(){r:=bufio.NewReader(os.Stdin);kept,_=r.ReadString('\\n');fmt.Println(ask()==\"y\")}"))
	if text := strings.Join(whys, "\n"); strings.Count(text, "outside a local variable") != 2 {
		t.Error(text)
	}
}

func TestParenthesizedLine(t *testing.T) {
	writes(t, `func main(){r:=bufio.NewReader(os.Stdin);s:="";(s),_=r.ReadString('\n');fmt.Println(strings.HasPrefix(s,"a"))}`, "s = r.read_line()")
}
