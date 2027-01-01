package plain

import (
	"bufio"
	"os"
	"path/filepath"
	"strings"
	"testing"
)

func TestFileLines(t *testing.T) {
	out := Emit(checked(t, `package main
import ("bufio";"os";"fmt")
func main() {
    name:=os.Args[1]
    file,err:=os.Open(name)
    if err!=nil{fmt.Println(err);return}
    defer file.Close()
    s:=bufio.NewScanner(file)
    for s.Scan(){
        line:=s.Text()
        fmt.Println(line)
    }
}`))
	if len(out.Refusals) > 0 {
		t.Fatal(out.Refusals)
	}
	for _, want := range []string{"args_os()", "for line in scan_lines(&file) {", "open ", "read_until"} {
		if !strings.Contains(rendered(out), want) {
			t.Errorf("missing %s", want)
		}
	}
	for _, avoid := range []string{"MESSAGES", "copy_within", "let line", "while"} {
		if strings.Contains(rendered(out), avoid) {
			t.Errorf("unneeded %s", avoid)
		}
	}
}

func TestLinesReadMoreThanOnce(t *testing.T) {
	for _, tc := range []struct{ body, loop string }{
		{"fmt.Println(s.Text());fmt.Println(s.Text())", "for line in scan_lines(&file) {"},
		{"line:=1;fmt.Println(line,s.Text())", "for line1 in scan_lines(&file) {"},
		{"fmt.Println(1)", "for _ in scan_lines(&file) {"},
	} {
		out := Emit(checked(t, `package main
import ("bufio";"os";"fmt")
func main() {
    file,err:=os.Open("data")
    if err!=nil{return}
    defer file.Close()
    s:=bufio.NewScanner(file)
    for s.Scan(){`+tc.body+`}
}`))
		if len(out.Refusals) > 0 {
			t.Fatal(out.Refusals)
		}
		if !strings.Contains(rendered(out), tc.loop) {
			t.Errorf("missing %q in %s", tc.loop, out.Files[0].Rust)
		}
	}
}

func TestLinesAreLentToOtherNames(t *testing.T) {
	for _, tc := range []struct{ body, want string }{
		{"line:=s.Text();whole:=line;fmt.Println(line,whole)", "let whole = line.as_slice();"},
		{"line:=s.Text();fmt.Println(line,s.Text())", "let line = line1.as_slice();"},
		{"line:=s.Text();rest:=line[1:];fmt.Println(line,rest)", "let rest = &line[1..];"},
	} {
		out := Emit(checked(t, `package main
import ("bufio";"os";"fmt")
func main() {
    file,err:=os.Open("data")
    if err!=nil{return}
    defer file.Close()
    s:=bufio.NewScanner(file)
    for s.Scan(){`+tc.body+`}
}`))
		if len(out.Refusals) > 0 {
			t.Fatal(out.Refusals)
		}
		if got := out.Files[0].Rust; !strings.Contains(got, tc.want) {
			t.Errorf("missing %q in %s", tc.want, got)
		}
	}
}

func TestLinesAreNotResumed(t *testing.T) {
	out := Emit(checked(t, `package main
import ("bufio";"os";"fmt")
func main() {
    file,err:=os.Open("data")
    if err!=nil{return}
    defer file.Close()
    s:=bufio.NewScanner(file)
    for range 2 {
        for s.Scan() {
            line:=s.Text()
            fmt.Println(line)
            break
        }
    }
}`))
	if len(out.Refusals) != 1 || !strings.Contains(out.Refusals[0].Reason, "read again after its loop") {
		t.Error(out.Refusals)
	}
}

func TestLinesEndWhereGoEnds(t *testing.T) {
	path := filepath.Join(t.TempDir(), "growing")
	add := func(text string) {
		f, err := os.OpenFile(path, os.O_CREATE|os.O_APPEND|os.O_WRONLY, 0600)
		if err != nil {
			t.Fatal(err)
		}
		defer f.Close()
		if _, err := f.WriteString(text); err != nil {
			t.Fatal(err)
		}
	}
	add("whole\npart")
	f, err := os.Open(path)
	if err != nil {
		t.Fatal(err)
	}
	defer f.Close()
	want := ""
	for lines := bufio.NewScanner(f); lines.Scan(); {
		want += lines.Text() + "\n"
		if lines.Text() == "part" {
			add("more\n")
		}
	}
	got := runRust(t, "mod helpers {"+scanLines+`}
use helpers::scan_lines;

fn main() {
    use std::io::Write;
    std::fs::write("growing", "whole\npart").unwrap();
    let file = std::fs::File::open("growing").unwrap();
    for line in scan_lines(&file) {
        println!("{}", String::from_utf8_lossy(&line));
        if line == b"part" {
            std::fs::File::options().append(true).open("growing").unwrap().write_all(b"more\n").unwrap();
        }
    }
}
`)
	if got != want {
		t.Errorf("lines are %q, in Go %q", got, want)
	}
}

func TestUnprovedFileLifetimes(t *testing.T) {
	for _, body := range []string{
		"f.Close()",
		"if len(os.Args)>1 {defer f.Close()}",
		"defer f.Close();fmt.Println(f)",
		"defer f.Close();s:=bufio.NewScanner(f);t:=bufio.NewScanner(f);fmt.Println(s.Scan(),t.Scan())",
		"defer f.Close();s:=bufio.NewScanner(f);s.Split(bufio.ScanWords);fmt.Println(s.Scan())",
		"defer f.Close();s:=bufio.NewScanner(f);for s.Scan(){a:=s.Text();s.Scan();fmt.Println(a)}",
	} {
		pkg := ""
		if strings.Contains(body, "bufio.") {
			pkg = `;"bufio"`
		}
		p := checked(t, `package main
import ("os";"fmt"`+pkg+`)
func main(){f,err:=os.Open("x");if err!=nil{fmt.Println(err);return};`+body+`}`)
		if len(Check(p)) == 0 {
			t.Errorf("unchecked: %s", body)
		}
	}
}

func TestBytePrinting(t *testing.T) {
	out := Emit(checked(t, `package main
import("fmt";"os";"bufio")
func main(){
    file,err:=os.Open("data")
    if err!=nil{fmt.Println("problem",err);return}
    defer file.Close()
    s:=bufio.NewScanner(file)
    for s.Scan(){
        text:=s.Text()
        fmt.Println("["+text+"]")
    }
}`))
	if len(out.Refusals) > 0 {
		t.Fatal(out.Refusals)
	}
	rust := out.Files[0].Rust
	if strings.Contains(rust, ".concat()") || strings.Contains(rust, `" ".as_bytes()`) {
		t.Fatal(rust)
	}
}

func TestCreatedFiles(t *testing.T) {
	made := `file,err:=os.Create("out");if err!=nil{fmt.Println(err);return};defer file.Close();`
	for _, test := range []struct{ name, body, want string }{
		{"a result nobody reads", made + `file.WriteString("a\n")`, `let _ = file.write_all(b"a\n");`},
		{"a test without the error", made + `if _,err:=file.WriteString("a");err!=nil{fmt.Println("bad")}`, `if file.write_all(b"a").is_err() {`},
		{"a printed error", made + `_,failed:=file.WriteString("a");if failed!=nil{fmt.Println(failed)}`, `if let Err(failed) = file`},
		{"a removal nobody checks", `os.Remove("out");fmt.Println()`, `let _ = remove("out");`},
		{"a removal", `if err:=os.Remove("out");err!=nil{fmt.Println(err)}`, `remove("out").map_err(|error| file_error("remove", "out", &error))`},
		{"an error kept", made + `_,failed:=file.WriteString("a");fmt.Println();if failed!=nil{fmt.Println(failed)}`, ""},
		{"an error read later", made + `_,failed:=file.WriteString("a");if failed!=nil{fmt.Println()};fmt.Println(failed)`, ""},
		{"a count", made + `n,failed:=file.WriteString("a");if failed!=nil{fmt.Println(n)}`, ""},
		{"an else that reads the error", `if err:=os.Remove("out");err!=nil{fmt.Println()}else{fmt.Println(err)}`, ""},
		{"a file that's never closed", `file,err:=os.Create("out");if err!=nil{return};file.WriteString("a");fmt.Println()`, ""},
		{"a file that's opened", `file,err:=os.Open("in");if err!=nil{return};defer file.Close();file.WriteString("a");fmt.Println()`, ""},
		{"a path with a zero byte", `os.Remove("a\x00b");fmt.Println()`, ""},
		{"a file that's kept", made + `other:=file;other.WriteString("a")`, ""},
	} {
		t.Run(test.name, func(t *testing.T) {
			out := Emit(checked(t, "package main\nimport(\"fmt\";\"os\")\nfunc main(){"+test.body+"}"))
			if test.want == "" {
				if len(out.Refusals) == 0 {
					t.Fatal("it isn't refused")
				}
				return
			}
			if len(out.Refusals) > 0 {
				t.Fatal(out.Refusals)
			}
			if text := out.Files[0].Rust; !strings.Contains(text, test.want) {
				t.Errorf("%s isn't in\n%s", test.want, text)
			}
		})
	}
}

func TestFileTextComparedWithNothing(t *testing.T) {
	for _, tc := range []struct{ code, want string }{
		{`line==""`, "if line.is_empty() {"},
		{`line!=""`, "if !line.is_empty() {"},
		{`line[:1]==""`, "if line[..1].is_empty() {"},
		{`line[:1]!=""`, "if !line[..1].is_empty() {"},
		{`line+"a"!=""`, `if ![line.as_slice(), b"a"].concat().is_empty() {`},
	} {
		out := Emit(checked(t, `package main;import("bufio";"fmt";"os");func main(){file,err:=os.Open("a");if err!=nil{return};defer file.Close();s:=bufio.NewScanner(file);for s.Scan(){line:=s.Text();if `+tc.code+`{fmt.Println(line)}}}`))
		if len(out.Refusals) > 0 {
			t.Fatal(tc.code, out.Refusals)
		}
		if text := onOneLine(out.Files[0].Rust); !strings.Contains(text, tc.want) {
			t.Errorf("%s isn't in\n%s", tc.want, text)
		}
	}
}
