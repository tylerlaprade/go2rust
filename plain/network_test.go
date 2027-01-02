package plain

import (
	"strings"
	"testing"
)

func TestParsedNetwork(t *testing.T) {
	const start = `package main;import ("fmt"; "net");func main(){_, n, err := net.ParseCIDR("::1/64");`
	out := Emit(checked(t, start+`if err!=nil{return};fmt.Println(n.String())}`))
	if len(out.Refusals) > 0 {
		t.Fatal(out.Refusals)
	}
	for _, code := range out.Helpers {
		if strings.Contains(code, "fn contains(") || strings.Contains(code, "fn mask_hex(") {
			t.Fatal(code)
		}
	}
}

func TestNetworkNeedsCheckedImmutableValue(t *testing.T) {
	const start = `package main;import ("fmt";"net"); func main(){_, n, err := net.ParseCIDR("::1/64");`
	for _, use := range []string{
		`fmt.Println(err,n.String())`,
		`if err!=nil{fmt.Println(err);return};fmt.Println(n.String())`,
		`if err!=nil{fmt.Println(n.String());return};fmt.Println(n.String())`,
		`if err!=nil{return};fmt.Println(n==nil)`,
		`if err!=nil{return};fmt.Println(n.IP)`,
		`if err!=nil{return};n.Mask[0]=0;fmt.Println(n.String())`,
		`if err!=nil{return};a:=n;fmt.Println(a.String())`,
		`if err!=nil{return};var a,b []*net.IPNet;a=append(a,n);b=append(b,n);fmt.Println(len(a),len(b))`,
		`if err!=nil{return};var a []*net.IPNet;for range 2{a=append(a,n)};fmt.Println(len(a))`,
	} {
		if out := Emit(checked(t, start+use+"}")); len(out.Refusals) == 0 {
			t.Errorf("accepted %s", use)
		}
	}
}

func TestNoNilNetworkInList(t *testing.T) {
	out := Emit(checked(t, `package main; import ("fmt";"net");func main(){var a []*net.IPNet; a=append(a,nil); for _,n:=range a {fmt.Println(n.String())}}`))
	if len(out.Refusals) == 0 {
		t.Error("accepted a nil element")
	}
}

func TestNetworkMethodsStayTogether(t *testing.T) {
	p := checked(t, `package main;import("os";"fmt";"net")
func main(){_,n,err:=net.ParseCIDR("::1/64");if err!=nil{return};fmt.Println(n.String()); if err:=os.Remove("missing");err!=nil{fmt.Println(err)}}`)
	out := Emit(p)
	text := out.Helpers["helpers.rs"]
	start := strings.Index(text, "impl Network {")
	end := strings.Index(text, "impl std::fmt::Display for Network")
	if start < 0 || end < start || strings.Contains(text[start:end], "fn message(") {
		t.Errorf("%v: %s", out.Refusals, text)
	}
}
