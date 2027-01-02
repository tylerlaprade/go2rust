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
		{`os.Args[1]`, `fmt.Println("no file:",err)`, `println!("no file: {err}");`},
		{`os.Args[1]`, `fmt.Printf("{no} file: %v\n",err)`, `println!("{{no}} file: {err}");`},
		{`os.Args[1]`, `fmt.Printf("%d%% %v (%5d)",n,err,n)`, `print!("{n}% {err} ({n:5})");`},
		{`os.Args[1]`, `fmt.Fprintf(os.Stderr,"今 %v\n",err)`, `eprintln!("今 {err}");`},
		{`os.Args[1]`, `fmt.Fprintln(os.Stderr,err)`, `eprintln!("{err}");`},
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
	for _, print := range []string{`s:=fmt.Sprintf("%v",err);fmt.Println(s)`} {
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
