package plain

import (
	"go/importer"
	"go/types"
	"strings"
	"testing"
)

func readingLines(declarations, body string) string {
	if !strings.Contains(body, "lines.Scan()") {
		body = "for lines.Scan(){" + body + "}"
	}
	imports := ""
	if strings.Contains(declarations, "errors.") {
		imports = "\"errors\";"
	}
	return "package main\nimport (" + imports + "\"bufio\";\"fmt\";\"os\";\"strings\")\n" + declarations + "\nfunc main(){fmt.Println(strings.TrimSpace(\" \"));file,err:=os.Open(\"in\");if err!=nil{fmt.Println(err);return};defer file.Close();lines:=bufio.NewScanner(file);" + body + "}"
}

const orError = `func f(s string)(string,error){if s==""{return "",errors.New("none")};return s,nil}`

func TestLinesOfAFileKeepTheirBytes(t *testing.T) {
	for _, c := range []struct{ declarations, body, rust string }{
		{"", `line:=lines.Text();line=strings.TrimSpace(line);fmt.Println(line)`, "line = line.trim_ascii().to_vec();"},
		{"", `line:=strings.TrimSpace(lines.Text());fmt.Println(line)`, "let line = input.trim_ascii();"},
		{"", `line:=lines.Text();if strings.HasPrefix(line,"λ")||strings.HasSuffix(line,";"){fmt.Println(line)}`, `line.starts_with("λ".as_bytes()) || line.ends_with(b";")`},
		{"", `var line string;line=lines.Text();fmt.Println(line)`, "let mut line"},
		{"", `line:="x";line+=lines.Text()+"y";fmt.Println(line)`, `line.extend_from_slice(b"y");`},
		{`func f(s string) string{return s}`, `fmt.Println(f(lines.Text()))`, "fn f(s: &[u8]) -> Vec<u8>"},
		{`func f(s string) (int,string){if s==""{return 1,""};return 2,"a"+s}`, `n,line:=f(lines.Text());fmt.Println(n,line)`, `(2, [b"a", s].concat())`},
		{`func f(s string) string{s=strings.TrimSpace(s);return s}`, `fmt.Println(f(lines.Text()))`, "s = s.trim_ascii();"},
		{"", `fmt.Println("a");line:=lines.Text();fmt.Println(line)`, "for input in"},
		{"", `last:="";for lines.Scan(){last=lines.Text()};fmt.Println(last)`, "last = line;"},
		{"", `all:="";for lines.Scan(){all+=lines.Text()};fmt.Println(all)`, "all.extend_from_slice(&line);"},
		{"", `var all strings.Builder;for lines.Scan(){all.WriteString(lines.Text())};fmt.Println(all.String())`, "all.extend_from_slice(&line);"},
		{"", `last:="";for lines.Scan(){for range 2{last=lines.Text()}};fmt.Println(last)`, "last = line.clone();"},
		{"", `last:="";for lines.Scan(){last=lines.Text();fmt.Println(lines.Text())};fmt.Println(last)`, "last = line.clone();"},
		{"", `out,err:=os.Create("out");if err!=nil{return};defer out.Close();for lines.Scan(){line:=lines.Text();out.WriteString(strings.TrimSpace(line)+"\n")}`, `write_all(&[line.trim_ascii(), b"\n"].concat())`},
		{"", `row:="<"+lines.Text();whole:=row+">";fmt.Println(whole)`, `[row.as_slice(), b">"].concat()`},
		{`func f(s string) string{row:="<"+s;return row+">"}`, `fmt.Println(f(lines.Text()))`, `[row.as_slice(), b">"].concat()`},
		{"", `line:=lines.Text();row:="a"+("bc"+line);fmt.Println(row)`, `[b"a".as_slice(), b"bc", line.as_slice()].concat()`},
		{"", "line:=lines.Text();row:=`a\n\"`+(`b\n\"`+line);fmt.Println(row)", "[br#\"a\n\"\"#.as_slice(), br#\"b\n\"\"#, line.as_slice()].concat()"},
		{"", `line:=lines.Text();fmt.Println(len(line[1:]))`, "line[1..].len() as isize"},
		{"", `parts:=strings.Split(lines.Text(),";");for _,part:=range parts{for _,c:=range part{fmt.Println(c)}}`, ".utf8_chunks()"},
		{"", `line:=lines.Text();if len(line[1:])==0{fmt.Println(line)}`, "if line[1..].is_empty() {"},
		{"", `line:=lines.Text();if len(line)<len("a"+line){fmt.Println(line)}`, `if line.len() < [b"a", line.as_slice()].concat().len() {`},
		{"", `line:=lines.Text();fmt.Println(line[1:][2:])`, "&line[1..][2..]"},
		{orError, `line,err:=f(lines.Text());if err!=nil{fmt.Println(err);return};fmt.Println(line)`, "fn f(s: &[u8]) -> Result<Vec<u8>, Box<dyn Error>>"},
		{orError, `line,err:=f(lines.Text());if err!=nil{return};fmt.Println(line)`, "Ok(s.to_vec())"},
		{orError, `line,err:=f(lines.Text());if err!=nil{return};line+="a";fmt.Println(line)`, `line.extend_from_slice(b"a");`},
		{orError, `if line,err:=f(lines.Text());err==nil{fmt.Println("a"+line)}`, `write_all(&[b"a", line.as_slice(), b"\n"].concat()).unwrap();`},
		{orError + `;func g(s string)(string,error){line,err:=f(s);if err!=nil{return "",err};return line,nil}`, `line,err:=g(lines.Text());if err!=nil{return};fmt.Println(line)`, "let line = f(s)?;"},
		{orError + `;func g(s string)(string,error){return f(s)}`, `line,err:=g(lines.Text());if err!=nil{return};fmt.Println(line)`, "fn g(s: &[u8]) -> Result<Vec<u8>, Box<dyn Error>>"},
		{`func f(s string)(string,int){return s,1};func g(s string)(string,int){return f(s)}`, `line,n:=g(lines.Text());fmt.Println(line,n)`, "fn g(s: &[u8]) -> (Vec<u8>, isize)"},
		{`func f(s string)(string,error){if s!="a"{return s,errors.New("b")};return "c",nil}`, `line,err:=f(lines.Text());if err!=nil{return};fmt.Println(line)`, "-> Result<String, Box<dyn Error>>"},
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
		{`func f(s string) (string,bool){return s,true};func g(s string) (t string,ok bool){t,ok=f(s);return}`, `fmt.Println(g(lines.Text()))`, text},
		{`func f(s string) (string,bool){return s,true}`, `var held any;held,ok:=f(lines.Text());fmt.Println(held,ok)`, text},
		{`var kept string`, `kept=lines.Text();fmt.Println(kept)`, text},
		{"", `line:=lines.Text();if strings.HasPrefix("abc",line){fmt.Println(line)}`, text},
		{"", `line:=lines.Text();if strings.Contains(line,"a"){fmt.Println(line)}`, text},
		{"", `parts:=strings.Split(lines.Text(),"::");fmt.Println(len(parts))`, text},
		{"", `line:=lines.Text();for i,c:=range line{fmt.Println(i,c)}`, text},
		{"", `line:=lines.Text();for _,c:=range line{line="";fmt.Println(c)}`, text},
		{"", `line:="a";for _,line=range []string{"b"}{};line=lines.Text();fmt.Println(line)`, ""},
		{`func f(s string)(string,int){if s!=""{return s,1};return g()};func g()(string,int){return "a",2}`, `line,n:=f(lines.Text());fmt.Println(line,n)`, change},
		{`func f(s string)(string,error){if s!=""{return s,nil};return g()};func g()(string,error){return "a",errors.New("b")}`, `line,err:=f(lines.Text());if err!=nil{return};fmt.Println(line)`, change},
		{`func f(s string)(string,int){return s,1};func g(s string)(line string,n int){return f(s)}`, `line,n:=g(lines.Text());fmt.Println(line,n)`, text},
		{`func f(s string)(string,error){return s,fmt.Errorf("no %s",s)}`, `_,err:=f(lines.Text());if err!=nil{fmt.Println(err)}`, text},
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

func TestLinesBetweenPackagesAreRefused(t *testing.T) {
	for _, source := range []string{
		`package notes;import("bufio";"os");func First()string{file,err:=os.Open("in");if err!=nil{return ""};defer file.Close();lines:=bufio.NewScanner(file);for lines.Scan(){return lines.Text()};return ""}`,
		`package notes;import("bufio";"fmt";"os";"strings");func Blank(line string)bool{return strings.TrimSpace(line)==""};func Show(){file,err:=os.Open("in");if err!=nil{return};defer file.Close();lines:=bufio.NewScanner(file);for lines.Scan(){fmt.Println(Blank(lines.Text()))}}`,
	} {
		own := checked(t, source)
		call := `notes.First()`
		if strings.Contains(source, "Blank(") {
			call = `notes.Blank("b ")`
		}
		program := checkedWith(t, types.Config{Importer: withPackage{importer.Default(), own.Types}}, `package main;import("fmt";"notes");func main(){fmt.Println(`+call+`)}`)
		out := Emit(program, own)
		if len(out.Refusals) != 1 || !strings.Contains(out.Refusals[0].Reason, "another package's function takes or returns file text") {
			t.Errorf("%s: %v", source, out.Refusals)
		}
	}
}

func TestListsOfLinesKeepBytes(t *testing.T) {
	out := Emit(checked(t, readingLines(`func split(a []string)([]string, []string){var b,c []string; for _,x:=range a {b=append(b,x)}; return b,c}`, `var a []string; a=append(a,lines.Text());b,c:=split(a);for _,x:=range b{fmt.Println(x,len(c))}`)))
	if len(out.Refusals) > 0 {
		t.Fatal(out.Refusals)
	}
	for _, wanted := range []string{"&[Vec<u8>]", "Vec<Vec<u8>>", "write_all("} {
		if !strings.Contains(rendered(out), wanted) {
			t.Errorf("missing %s: %s", wanted, rendered(out))
		}
	}
}

func TestLineListsCannotMixRepresentations(t *testing.T) {
	for _, c := range []struct{ decls, body string }{
		{`func rows()([]string,[]string){var a,b []string;return a,b}`, `a,b:=rows();a=append(a,lines.Text());fmt.Println(len(a),len(b))`},
		{`func show(a []string){fmt.Println(len(a))}`, `var a []string;a=append(a,lines.Text());show(a);show([]string{"s"})`},
		{"", `var a []string;a=append(a,lines.Text());for _,x:=range a{x="p";fmt.Println(x)}`},
		{"", `var a []string;a=append(a,lines.Text());fmt.Println(strings.Join(a," "))`},
	} {
		if out := Emit(checked(t, readingLines(c.decls, c.body))); len(out.Refusals) == 0 {
			t.Errorf("accepted %s", c.body)
		}
	}
}

func TestOnlySavingTheCurrentLineMovesIt(t *testing.T) {
	for _, body := range []string{`all=append(all,lines.Text())`, `s:=lines.Text();all=append(all,s)`} {
		out := Emit(checked(t, readingLines("", `var all []string;for lines.Scan(){`+body+`};fmt.Println(len(all))`)))
		if len(out.Refusals) > 0 {
			t.Fatal(out.Refusals)
		}
		if rust := out.Files[0].Rust; !strings.Contains(rust, ".push(") || strings.Contains(rust, ".clone()") || strings.Contains(rust, ".to_vec()") {
			t.Errorf("%s", rust)
		}
	}
}
