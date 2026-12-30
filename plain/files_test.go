package plain

import (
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
	for _, want := range []string{"args_os()", "while", "open ", "65536"} {
		if !strings.Contains(rendered(out), want) {
			t.Errorf("missing %s", want)
		}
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
