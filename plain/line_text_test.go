package plain

import (
	"strings"
	"testing"
)

func readingLines(declarations, body string) string {
	return "package main\nimport (\"bufio\";\"fmt\";\"os\";\"strings\")\n" + declarations + "\nfunc main(){fmt.Println(strings.TrimSpace(\" \"));file,err:=os.Open(\"in\");if err!=nil{fmt.Println(err);return};defer file.Close();lines:=bufio.NewScanner(file);for lines.Scan(){" + body + "}}"
}

func TestLinesOfAFileKeepTheirBytes(t *testing.T) {
	for _, c := range []struct{ declarations, body, rust string }{
		{"", `line:=lines.Text();line=strings.TrimSpace(line);fmt.Println(line)`, "line = trim_space(&line).to_vec();"},
		{"", `line:=strings.TrimSpace(lines.Text());fmt.Println(line)`, "let line = trim_space(&line1);"},
		{"", `line:=lines.Text();if strings.HasPrefix(line,"λ")||strings.HasSuffix(line,";"){fmt.Println(line)}`, `line.starts_with("λ".as_bytes()) || line.ends_with(b";")`},
		{"", `var line string;line=lines.Text();fmt.Println(line)`, "let mut line"},
		{"", `line:="x";line+=lines.Text()+"y";fmt.Println(line)`, `line.extend_from_slice(b"y");`},
		{`func f(s string) string{return s}`, `fmt.Println(f(lines.Text()))`, "fn f(s: &[u8]) -> Vec<u8>"},
		{`func f(s string) (int,string){if s==""{return 1,""};return 2,"a"+s}`, `n,line:=f(lines.Text());fmt.Println(n,line)`, `(2, [b"a", s].concat())`},
		{`func f(s string) string{s=strings.TrimSpace(s);return s}`, `fmt.Println(f(lines.Text()))`, "s = trim_space(s);"},
	} {
		out := Emit(checked(t, readingLines(c.declarations, c.body)))
		if len(out.Refusals) > 0 {
			t.Errorf("%s %s: %v", c.declarations, c.body, out.Refusals)
			continue
		}
		var rust strings.Builder
		for _, f := range out.Files {
			rust.WriteString(f.Rust)
		}
		if !strings.Contains(rust.String(), c.rust) {
			t.Errorf("%s %s: no %q in\n%s", c.declarations, c.body, c.rust, &rust)
		}
	}
}

func TestLinesThatCannotKeepTheirBytesAreRefused(t *testing.T) {
	change, text := "no rule covers this change to text from a file", "file text may contain bytes outside UTF-8 here"
	for _, c := range []struct{ declarations, body, why string }{
		{`func f(s string) string{s="a"+s;return s}`, `fmt.Println(f(lines.Text()))`, change},
		{`func f(s string,u string) string{s=u;return s}`, `fmt.Println(f(lines.Text(),lines.Text()))`, change},
		{`func f(s string) string{s+="a";return s}`, `fmt.Println(f(lines.Text()))`, change},
		{"", `line:=lines.Text();line+=line;fmt.Println(line)`, change},
		{"", `line:=lines.Text();f:=func(){line="a"};f();fmt.Println(line)`, change},
		{"", `a,b:=lines.Text(),"x";a,b=b,a;fmt.Println(a,b)`, ""},
		{"", `line,n:=lines.Text(),1;line=lines.Text();line,n="x",2;fmt.Println(line,n)`, change},
		{"", `for _,line:=range []string{"b"}{line=lines.Text();fmt.Println(line)}`, change},
		{`func f(s string) (r string){r=s;return}`, `fmt.Println(f(lines.Text()))`, ""},
		{`func f(s string) (r string){return s}`, `fmt.Println(f(lines.Text()))`, ""},
		{`func f(s string) string{return s}`, `g:=f;fmt.Println(f(lines.Text()),g("a"))`, "a function that returns file text is used as a value"},
		{`var kept string`, `kept=lines.Text();fmt.Println(kept)`, text},
		{"", `line:=lines.Text();if strings.HasPrefix("abc",line){fmt.Println(line)}`, text},
		{"", `line:=lines.Text();if strings.Contains(line,"a"){fmt.Println(line)}`, text},
		{"", `line:="a";for _,line=range []string{"b"}{};line=lines.Text();fmt.Println(line)`, ""},
	} {
		out := Emit(checked(t, readingLines(c.declarations, c.body)))
		found := len(out.Refusals) > 0 && c.why == ""
		for _, r := range out.Refusals {
			found = found || c.why != "" && strings.Contains(r.Reason, c.why)
		}
		if !found {
			t.Errorf("%s %s: %v, want %q", c.declarations, c.body, out.Refusals, c.why)
		}
	}
}
