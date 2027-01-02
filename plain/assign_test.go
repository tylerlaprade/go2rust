package plain

import (
	"strings"
	"testing"
)

func TestOneLetForEachVariable(t *testing.T) {
	for code, want := range map[string]string{
		"a,b:=1,2;print(a,b)":            "let a: isize = 1; let b: isize = 2;",
		"var a,b int;print(a,b)":         "let a: isize = 0; let b: isize = 0;",
		"a,b:=1,2;{a,b:=b,a;print(a,b)}": "let (a, b): (isize, isize) = (b, a);",
	} {
		if text := oneLine(t, "package main\nfunc main(){"+code+"}"); !strings.Contains(text, want) {
			t.Errorf("missing %s: %s", want, text)
		}
	}
}

func TestNegativeMapKey(t *testing.T) {
	text := oneLine(t, `package main;func main(){m:=map[int]int{};m[-1]%=5;println(len(m))}`)
	if !strings.Contains(text, " = -1isize;") {
		t.Fatal(text)
	}
}

func TestAnElementIsWrittenInPlace(t *testing.T) {
	const start = `package main
import "math/rand"
func give() int {return 1}
func main(){a,b,c:=[]int{1,2,3},[2][3]int{},[3]int{0,1};i:=rand.Intn(1)+give();`
	for code, want := range map[string]string{
		"a[i]+=44-i":         "a[i as usize] += 44 - i;",
		"a[i]+=2":            "a[i as usize] += 2;",
		"a[i]=i*i":           "a[i as usize] = i * i;",
		"a[i]++":             "a[i as usize] += 1;",
		"a[i]/=i":            "a[i as usize] = a[i as usize].wrapping_div(i);",
		"a[i]=a[i+1]+len(a)": "a[i as usize] = a[(i + 1) as usize] + a.len() as isize;",
		"b[i][c[0]]-=a[i]":   "b[i as usize][c[0] as usize] -= a[i as usize];",
		"a[i]=rand.Intn(2)":  "a[i as usize] = fastrand::",
		"a[i]=give()":        "a[i as usize] = give();",
		"c[c[0]]=5":          "c[c[0] as usize] = 5;",
	} {
		if text := oneLine(t, start+code+";println(a[0],b[0][0],c[0],i)}"); !strings.Contains(text, want) {
			t.Errorf("%s: no %s in %s", code, want, text)
		}
	}
	for code, unwanted := range map[string]string{
		"a[i]+=give()": "+= give();",
		"a[give()]=5":  "] = 5;",
	} {
		if text := oneLine(t, start+code+";println(a[0],b[0][0],c[0],i)}"); strings.Contains(text, unwanted) {
			t.Errorf("%s: the call may change the place in %s", code, text)
		}
	}
}
