package plain

import (
	"strings"
	"testing"
)

func TestFileReadInAnIf(t *testing.T) {
	text := oneLine(t, `package main
import "os"
func show(a []byte){print(len(a))}
func main(){if f,e:=os.ReadFile(os.Args[1]);e==nil{show(f)}else{print("none")}}`)
	for _, part := range []string{"if let Ok(f) = std::fs::read(std::env::args_os().nth(1).unwrap()) {", "show(&f);", "} else {"} {
		if !strings.Contains(text, part) {
			t.Errorf("missing %s: %s", part, text)
		}
	}
	for _, code := range []string{
		"if f,e:=os.ReadFile(os.Args[1]);e==nil{print(e==nil,len(f))}",
		"if f,e:=os.ReadFile(os.Args[1]);e==nil{print(1)}else{print(len(f))}",
		"if f,e:=os.ReadFile(os.Args[1]);e!=nil{print(len(f))}",
	} {
		if len(Check(checked(t, "package main\nimport \"os\"\nfunc main(){"+code+"}"))) == 0 {
			t.Errorf("accepted %s", code)
		}
	}
}
