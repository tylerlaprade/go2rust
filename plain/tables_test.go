package plain

import "testing"

func TestBigArraysStayInTheirFunction(t *testing.T) {
	for code, stays := range map[string]bool{
		"var a [30000]byte;a[1]++;print(a[1]==1,len(a))":           true,
		"i,a:=1,[3e4]byte{};a[i]=2;for j:=range a{print(a[j]==1)}": true,
		"a:=[3e4]byte{};b:=a;print(b[1]==1)":                       false,
		"a:=[3e4]byte{};for _,x:=range a{print(x==1)}":             false,
		"a:=[3e4]byte{1};print(a[1]==1)":                           false,
		"var a [100000]int;print(a[1])":                            false,
		"var a [20000]int;var b [20000]int;print(a[1],b[1])":       false,
	} {
		reasons := Check(checked(t, "package main\nfunc main(){"+code+"}"))
		if (len(reasons) == 0) != stays {
			t.Errorf("%s: %v", code, reasons)
		}
	}
}
