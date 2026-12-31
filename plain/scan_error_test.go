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
if err:=s.Err();err!=nil{fmt.Println("reading:",err)}`, []string{`let mut s = scan_lines(&file, "data");`, "for line in &mut s {", "if let Some(err) = &s.error {", `println!("reading: {err}");`, "error: Option<String>"}},
		{`"data"`, `for s.Scan(){text:=s.Text();fmt.Println(text)}
if err:=s.Err();err!=nil{fmt.Println(err);os.Exit(1)}`, []string{"for text in &mut s {", "std::process::exit(1)"}},
		{`"data"`, `for s.Scan(){n++}
if s.Err()!=nil{fmt.Println("failed")}`, []string{"for _ in &mut s {", "if s.error.is_some() {"}},
		{`"data"`, `read:
for s.Scan(){for{break read}}
n++
if err:=s.Err();err!=nil{fmt.Println(err)}else{n++}`, []string{"if let Some(err) = &s.error {", "} else {"}},
		{`"data"`, `for s.Scan(){n++}
if err:=s.Err();err!=nil{fmt.Println("failed")}
if s.Err()!=nil{fmt.Println(n)}`, []string{"if s.error.is_some() {"}},
		{`os.Args[1]`, `for s.Scan(){fmt.Println(s.Text())}
if err:=s.Err();err!=nil{fmt.Println("reading:",err)}`, []string{"scan_lines(&file, std::env::args_os().nth(1).unwrap())", "path: impl AsRef<std::ffi::OsStr>", "error: Option<Vec<u8>>", `write_bytes(&[b"reading: ", &err, b"\n"]);`}},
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
	}
}

func TestAScannersErrorIsRefusedElsewhere(t *testing.T) {
	for _, loop := range []string{
		`for s.Scan(){n++}
if err:=s.Err();err==nil{fmt.Println(err)}`,
		`for s.Scan(){n++}
if err:=s.Err();err!=nil{n++}else{fmt.Println(err)}`,
		`for s.Scan(){n++}
fmt.Println(s.Err())`,
		`for s.Scan(){if s.Err()!=nil{n++}}`,
		`if err:=s.Err();err!=nil{fmt.Println(err)}
for s.Scan(){n++}`,
	} {
		if len(Check(checked(t, scanProgram(`"data"`, loop)))) == 0 {
			t.Errorf("accepted %s", loop)
		}
	}
}
