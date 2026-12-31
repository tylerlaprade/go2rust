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

func TestAnElementIsWrittenInPlace(t *testing.T) {
	const start = `package main
import "math/rand"
type box struct{items []int}
func give() int {return 1}
func main(){a,b:=[]int{1,2,3},box{[]int{4,5}};i:=rand.Intn(1)+give();`
	for code, want := range map[string]string{
		"a[i]+=2":            "a[i as usize] += 2;",
		"a[i]=i*i":           "a[i as usize] = i * i;",
		"a[i]++":             "a[i as usize] += 1;",
		"a[i]/=i":            "a[i as usize] = a[i as usize].wrapping_div(i);",
		"a[i]=a[i+1]+len(a)": "a[i as usize] = a[(i + 1) as usize] + a.len() as isize;",
		"b.items[i]-=a[i]":   "b.items[i as usize] -= a[i as usize];",
		"a[i]=rand.Intn(2)":  "a[i as usize] = fastrand::",
		"a[i]=give()":        "a[index1] = value2;",
		"a[a[0]]=5":          "a[index1] = value2;",
		"a[len(a)-i]=5":      "a[index1] = value2;",
	} {
		if text := oneLine(t, start+code+";println(a[0],b.items[0],i)}"); !strings.Contains(text, want) {
			t.Errorf("%s: no %s in %s", code, want, text)
		}
	}
}
