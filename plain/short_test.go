package plain

import (
	"strings"
	"testing"
)

func TestKnownTypes(t *testing.T) {
	p := checked(t, `package main
import ("fmt";"os";"strconv";"errors")
func twice(n int) int { return n * 2 }
func main(){
 a:=make([]int,1,3)
 b:=a[:2]
 p:=&b[0]
 a=append(a,7)
 *p=8
 n,err:=strconv.Atoi("9")
 if err!=nil{fmt.Println(err,errors.Is(err,strconv.ErrRange));os.Exit(2)}
 x:=twice(3)
 fmt.Println(x,n-1)
}`)
	out := Emit(p)
	if len(out.Refusals) != 0 {
		t.Fatal(out.Refusals)
	}
	s := out.Files[0].Rust
	for _, want := range []string{"let mut a = IntSlice::new", "let b = a.view", "let p = b.pointer", "a.append([7])", "p.set(8)", "n - 1", "let (n, err) = atoi", "exit(2)", "let x = twice(3)", "n * 2"} {
		if !strings.Contains(s, want) {
			t.Errorf("missing %q in %s", want, strings.Split(s, "use std::{cell")[0])
		}
	}
	for _, avoid := range []string{"2isize", "1isize", "3isize"} {
		if strings.Contains(s, avoid) {
			t.Errorf("unnecessary %q", avoid)
		}
	}
}

func TestFinalExitCode(t *testing.T) {
	p := checked(t, `package main
import "os"
func main(){os.Exit(4294967295)}`)
	out := Emit(p)
	if len(out.Refusals) != 0 || !strings.Contains(out.Files[0].Rust, "exit(-1)") {
		t.Fatal(out)
	}
}
