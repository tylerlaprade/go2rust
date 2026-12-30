package plain

import (
	"strings"
	"testing"
)

func TestMixedStorage(t *testing.T) {
	for _, tc := range []struct {
		src    string
		accept bool
	}{
		{`import "errors"
 func main(){a:=[]int{2};p:=&a[0];err:=errors.New("broken");if err!=nil{*p++}}`, true},
		{`type Problem struct{N int}
 func (p Problem)Error()string{return "broken"}
 func main(){var err error=Problem{1};_=err}`, false},
		{`type IntSlice struct{N int}
 func main(){a:=[]int{2}; p:=&a[0];*p++}`, false},
		{`func pair()(int,int){return 1,2}
 func both(a,b int){}
 func main(){both(pair())}`, false},
	} {
		p := checked(t, "package main\n"+tc.src)
		out := Emit(p)
		if (len(out.Files) > 0) != tc.accept {
			t.Errorf("%s: %v", tc.src, out.Refusals)
		}
	}
}

func TestGuardedMessage(t *testing.T) {
	p := checked(t, `package main
import("errors";"fmt")
func main(){
 err:=errors.New("broken")
 if err!=nil{fmt.Println("failed",err)}
 if err!=nil{err=nil;fmt.Println(err)}
}`)
	out := Emit(p)
	if len(out.Refusals) > 0 {
		t.Fatal(out.Refusals)
	}
	text := out.Files[0].Rust
	if !strings.Contains(text, `println!("failed {err}")`) || !strings.Contains(text, "describe(err.as_ref())") {
		t.Fatal(text)
	}
}
