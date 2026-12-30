package plain

import (
	"strings"
	"testing"
)

func TestCountedLoops(t *testing.T) {
	for _, test := range []struct{ code, want string }{
		{"n:=len(a);for i:=0;i<n;i++{fmt.Println(a[i])}", "in &a[..n]"},
		{"for i:=0;i<len(a);i++{fmt.Println(a[i])}", "in &a"},
		{"n:=3;for i:=0;i<n;i++{fmt.Println(i)}", "for i in 0isize..n"},
		{"for i:=0;i<len(a);i++{a[i]++;fmt.Println(i)}", "while i <"},
		{"for i:=1;i<=2;i++{fmt.Println(i)}", "for i in 1isize..=2isize"},
		{"for i:=1;i<3;i++{i++;fmt.Println(i)}", "while i <"},
		{"n:=3;for i:=1;i<n;i++{n--;fmt.Println(i)}", "while i <"},
		{"for i:=0;i<len(a);i++{if i==0{a=append(a,1)};fmt.Println(i)}", "while i <"},
		{"for i:=int8(1);i<=127;i++{fmt.Println(i);break}", "while i <="},
		{"for i:=0;i<len(a);i++{fmt.Println(i-1)}", "a.len() as isize"},
		{"n:=len(a);fmt.Println(n-1)", "a.len() as isize"},
		{"n:=len(a);if n>0{fmt.Println(a[n])}", "n: usize = a.len()"},
	} {
		p := checked(t, "package main\nimport \"fmt\"\nfunc main(){a:=[]int{1,2,3};_=a[0];"+test.code+"}")
		out := Emit(p)
		if len(out.Refusals) > 0 {
			t.Error(out.Refusals)
			continue
		}
		if !strings.Contains(out.Files[0].Rust, test.want) {
			t.Errorf("want %s in %s", test.want, out.Files[0].Rust)
		}
	}
}
