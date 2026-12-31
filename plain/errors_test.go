package plain

import (
	"strings"
	"testing"
)

func TestOpenErrorsInPatterns(t *testing.T) {
	for _, tc := range []struct{ path, print, want string }{
		{`"data"`, `fmt.Println("no file:",err)`, `println!("no file: {err}");`},
		{`"data"`, `fmt.Printf("no file: %v\n",err)`, `println!("no file: {err}");`},
		{`"data"`, `fmt.Fprintf(os.Stderr,"no file: %v\n",err)`, `eprintln!("no file: {err}");`},
		{`"data"`, `fmt.Fprintln(os.Stderr,err)`, `eprintln!("{err}");`},
		{`os.Args[1]`, `fmt.Println("no file:",err)`, `write_bytes(&[b"no file: ", &err, b"\n"]);`},
		{`os.Args[1]`, `fmt.Printf("{no} file: %v\n",err)`, `write_bytes(&[b"{no} file: ", &err, b"\n"]);`},
		{`os.Args[1]`, `fmt.Printf("%d%% %v (%5d)",n,err,n)`, `write_bytes(&[format!("{n}% ").as_bytes(), &err, format!(" ({n:5})").as_bytes()]);`},
		{`os.Args[1]`, `fmt.Fprintf(os.Stderr,"今 %v\n",err)`, `write_error(&["今 ".as_bytes(), &err, b"\n"]);`},
		{`os.Args[1]`, `fmt.Fprintln(os.Stderr,err)`, `write_error(&[&err, b"\n"]);`},
	} {
		out := Emit(checked(t, `package main
import ("bufio";"os";"fmt")
func main() {
    n:=2
    fmt.Println(n)
    file,err:=os.Open(`+tc.path+`)
    if err!=nil{`+tc.print+`;return}
    defer file.Close()
    s:=bufio.NewScanner(file)
    for s.Scan(){fmt.Println(s.Text())}
}`))
		if len(out.Refusals) > 0 {
			t.Errorf("%s: %v", tc.print, out.Refusals)
		} else if text := rendered(out); !strings.Contains(text, tc.want) {
			t.Errorf("%s: missing %s: %s", tc.print, tc.want, text)
		}
	}
	for _, print := range []string{`fmt.Printf("%9v",err)`, `s:=fmt.Sprintf("%v",err);fmt.Println(s)`} {
		if len(Check(checked(t, `package main
import ("bufio";"os";"fmt")
func main() {
    file,err:=os.Open(os.Args[1])
    if err!=nil{`+print+`;return}
    defer file.Close()
    s:=bufio.NewScanner(file)
    for s.Scan(){fmt.Println(s.Text())}
}`))) == 0 {
			t.Errorf("accepted %s", print)
		}
	}
}
