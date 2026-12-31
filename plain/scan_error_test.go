package plain

import (
	"strings"
	"testing"
)

func scanProgram(path, loop string) string {
	return `package main
import ("bufio";"os";"fmt")
func main() {
    file,err:=os.Open(` + path + `)
    if err!=nil{return}
    defer file.Close()
    s:=bufio.NewScanner(file)
    n:=0
    ` + loop + `
    fmt.Println(n)
}`
}

func TestAScannersError(t *testing.T) {
	for _, tc := range []struct {
		path, loop string
		want       []string
	}{
		{`"data"`, `for s.Scan(){fmt.Println(s.Text())}
if err:=s.Err();err!=nil{fmt.Println("reading:",err)}`, []string{`scan_lines(&file, "data")`, "let line = match line {", "Ok(line) => line,", "Err(err) => {", `println!("reading: {err}");`, "break;", "Result<Vec<u8>, String>"}},
		{`"data"`, `for s.Scan(){text:=s.Text();fmt.Println(text)}
if err:=s.Err();err!=nil{fmt.Println(err);os.Exit(1)}`, []string{"for text in s {", "let text = match text {", "Ok(text) => text,", "std::process::exit(1)"}},
		{`"data"`, `for s.Scan(){n++}
if s.Err()!=nil{fmt.Println("failed")}`, []string{"for line in s {", "if line.is_err() {", "break;"}},
		{`os.Args[1]`, `for s.Scan(){fmt.Println(s.Text())}
if err:=s.Err();err!=nil{fmt.Println("reading:",err)}`, []string{"scan_lines(&file, std::env::args_os().nth(1).unwrap())", "path: impl AsRef<std::ffi::OsStr>", "Result<Vec<u8>, Vec<u8>>", `write_bytes(&[b"reading: ", &err, b"\n"]);`}},
	} {
		out := Emit(checked(t, scanProgram(tc.path, tc.loop)))
		if len(out.Refusals) > 0 {
			t.Errorf("%s: %v", tc.loop, out.Refusals)
			continue
		}
		text := rendered(out)
		for _, want := range tc.want {
			if !strings.Contains(text, want) {
				t.Errorf("%s: missing %s: %s", tc.loop, want, text)
			}
		}
		if strings.Contains(tc.loop, "os.Exit") && strings.Contains(text, "break;") {
			t.Errorf("%s: %s", tc.loop, text)
		}
	}
}

func TestAScannersErrorIsRefusedElsewhere(t *testing.T) {
	for _, loop := range []string{
		`for s.Scan(){if n>3{break};n++}
if err:=s.Err();err!=nil{fmt.Println(err)}`,
		`read:
for s.Scan(){for{break read}}
if err:=s.Err();err!=nil{fmt.Println(err)}`,
		`for s.Scan(){n++}
n++
if err:=s.Err();err!=nil{fmt.Println(err)}`,
		`for s.Scan(){n++}
if err:=s.Err();err!=nil{fmt.Println(err)}else{n++}`,
		`for s.Scan(){n++}
if err:=s.Err();err==nil{fmt.Println(err)}`,
		`for s.Scan(){n++}
fmt.Println(s.Err())`,
		`line:=1
for s.Scan(){fmt.Println(s.Text())}
if err:=s.Err();err!=nil{fmt.Println(line,err)}`,
		`Line:=1
for s.Scan(){fmt.Println(s.Text())}
if err:=s.Err();err!=nil{fmt.Println(Line,err)}`,
		`if err:=s.Err();err!=nil{fmt.Println(err)}
for s.Scan(){n++}`,
	} {
		if len(Check(checked(t, scanProgram(`"data"`, loop)))) == 0 {
			t.Errorf("accepted %s", loop)
		}
	}
	around := `package main
import ("bufio";"os";"fmt")
func main() {
    file,err:=os.Open("data")
    if err!=nil{return}
    defer file.Close()
    s:=bufio.NewScanner(file)
    for i:=0;i<2;i++{
    for s.Scan(){fmt.Println(i)}
    if err:=s.Err();err!=nil{fmt.Println(err);continue}
    }
}`
	if len(Check(checked(t, around))) == 0 {
		t.Error("accepted a continue of the loop around")
	}
}
