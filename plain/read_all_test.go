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
