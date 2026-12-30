package plain

import (
	"strings"
	"testing"
)

func TestReadBytes(t *testing.T) {
	p := checked(t, `package main
import ("os";"strings";"fmt")
func main(){
 data,err:=os.ReadFile(os.Args[1]);if err!=nil{os.Exit(1)}
 for _,line:=range strings.SplitAfter(string(data),"\n"){fmt.Print(line)}
}`)
	out := Emit(p)
	if len(out.Refusals) > 0 {
		t.Fatal(out.Refusals)
	}
	if strings.Contains(rendered(out), "#![allow(") {
		t.Fatal(rendered(out))
	}
	for _, want := range []string{"std::fs::read", "args_os()", ".split_inclusive(", ".write_all("} {
		if !strings.Contains(rendered(out), want) {
			t.Errorf("missing %q in %s", want, rendered(out))
		}
	}
}

func TestPartialReadsCannotBeDiscarded(t *testing.T) {
	p := checked(t, `package main
import ("os";"fmt")
func main(){data,err:=os.ReadFile(os.Args[1]);if err!=nil{fmt.Println(len(data));return}}`)
	if len(Check(p)) == 0 {
		t.Fatal("loses partial data on failure")
	}
}
