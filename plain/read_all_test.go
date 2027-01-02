package plain

import (
	"strings"
	"testing"
)

func TestCheckedReadAll(t *testing.T) {
	const first = `package main
import ("io";"os";"log")
func main(){`
	for _, code := range []string{
		"data,err:=io.ReadAll(os.Stdin);if err!=nil{log.Fatal(err)};println(len(data))",
		"data,err:=io.ReadAll(os.Stdin);if err!=nil{log.Fatalf(\"read: %s\",err)};println(len(data))",
	} {
		out := Emit(checked(t, first+code+"}"))
		if len(out.Refusals) > 0 {
			t.Error(out.Refusals)
			continue
		}
		rust := rendered(out)
		for _, want := range []string{"read_to_end", "read /dev/stdin:", "exit(1)", "chrono::Local::now()"} {
			if !strings.Contains(rust, want) {
				t.Errorf("missing %s in %s", want, rust)
			}
		}
	}
	for _, code := range []string{
		"data,err:=io.ReadAll(os.Stdin);if err!=nil{log.Print(err)};println(len(data))",
		"data,err:=io.ReadAll(os.Stdin);if err!=nil{log.Fatal(len(data),err)}",
		"data,err:=io.ReadAll(os.Stdout);if err!=nil{log.Fatal(err)};println(len(data))",
		"for range 2{data,err:=io.ReadAll(os.Stdin);if err!=nil{log.Fatal(err)};println(len(data))}",
		"data,_:=io.ReadAll(os.Stdin);log.Print(len(data))",
	} {
		if len(Emit(checked(t, first+code+"}")).Refusals) == 0 {
			t.Errorf("accepted %s", code)
		}
	}
}

func TestInputParameters(t *testing.T) {
	const read = `package main
import ("fmt";"io";"os")
func main(){b,err:=io.ReadAll(os.Stdin);if err!=nil{return};show(string(b));show("λ")}
func show(s string){`
	for _, use := range []string{"fmt.Println(len(s))", "if s!=\"\" {fmt.Println(s[0])}"} {
		out := Emit(checked(t, read+use+"}"))
		if len(out.Refusals) > 0 {
			t.Error(out.Refusals)
			continue
		}
		code := rendered(out)
		if !strings.Contains(code, "fn show(s: &[u8])") || !strings.Contains(code, "show(&b)") {
			t.Error(code)
		}
	}
	for _, use := range []string{"fmt.Println(s[:]) ;var saved any=s;fmt.Println(saved)", "for i:=range s{fmt.Println(i)}"} {
		if len(Emit(checked(t, read+use+"}")).Refusals) == 0 {
			t.Errorf("accepted %s", use)
		}
	}
}
