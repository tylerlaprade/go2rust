package plain

import (
	"strings"
	"testing"
)

func TestPlainSortComparison(t *testing.T) {
	for _, method := range []string{"Slice", "SliceStable"} {
		start := `package main
import "sort"
func main(){a:=[]int{3,1,2};sort.` + method + `(a,func(i,j int)bool{`
		end := `})}`
		for body, want := range map[string]string{
			"return a[i]<a[j]": ".sort()",
			"return a[j]>a[i]": ".sort()",
			"return a[i]>a[j]": ".sort_by(",
		} {
			if rust := oneLine(t, start+body+end); !strings.Contains(rust, want) {
				t.Errorf("%s: %s", body, rust)
			}
		}
		for _, body := range []string{"return a[i]<a[i]", "return a[i]<=a[j]", "a[i]++;return a[i]<a[j]", "return i<j"} {
			if why := Check(checked(t, start+body+end)); len(why) == 0 {
				t.Errorf("accepted %s", body)
			}
		}
	}
}

func TestPlainCommandStreams(t *testing.T) {
	const start = `package main
import ("fmt";"os";"os/exec")
func main(){cmd:=exec.Command("tool","a b");cmd.Stdout=os.Stdout;`
	rust := oneLine(t, start+`if err:=cmd.Run();err!=nil{fmt.Println(err)}}`)
	for _, want := range []string{`Command::new("tool")`, `.arg("a b")`, ".stdin(", ".stderr(", ".status()", ".success()"} {
		if !strings.Contains(rust, want) {
			t.Errorf("missing %s in %s", want, rust)
		}
	}
	if strings.Contains(rust, ".stdout(") {
		t.Errorf("inherited stdout was redirected in %s", rust)
	}
	for _, body := range []string{"cmd.Dir=\"x\";cmd.Run()", "cmd.Run();cmd.Run()", "other:=cmd;other.Run()", "cmd.Stderr=os.Stdout;cmd.Run()", "for i:=0;i<2;i++{cmd.Run()}"} {
		if why := Check(checked(t, start+body+";fmt.Println()}")); len(why) == 0 {
			t.Errorf("accepted %s", body)
		}
	}
}

func TestPlainCommandArguments(t *testing.T) {
	for _, test := range []struct{ args, want string }{
		{`os.Args[1:]...`, ".args(env::args_os().skip(1))"},
		{`args[1:]...`, ".args(args[1..].iter())"},
		{`args...`, ".args(args.iter())"},
	} {
		rust := oneLine(t, `package main
import ("os";"os/exec")
func main(){args:=[]string{"tool","hello"};cmd:=exec.Command(args[0],`+test.args+`);cmd.Stdin=os.Stdin;cmd.Run()}`)
		if !strings.Contains(rust, test.want) || strings.Contains(rust, ".stdin(") {
			t.Errorf("%s: %s", test.args, rust)
		}
	}
}

func TestPlainDecimalLog(t *testing.T) {
	rust := oneLine(t, `package main
import "math"
func main(){println(math.Log10(100)>1)}`)
	if !strings.Contains(rust, ".log10()") {
		t.Error(rust)
	}
}
