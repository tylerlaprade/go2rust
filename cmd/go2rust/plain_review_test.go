package main

import (
	"path/filepath"
	"strings"
	"testing"
)

func TestPlainReviewNames(t *testing.T) {
	for name, src := range map[string]string{
		"write":          `import "fmt"; type Write struct{X int};func main(){fmt.Print(Write{1}.X)}`,
		"std_module":     `import "os";func main(){process:=2;println(process);os.Exit(0)}`,
		"imported_sleep": `import "time";func main(){sleeps:=[]int{2};for i:=range sleeps{println(sleeps[i]);time.Sleep(1)}}`,
		"worker_name":    `import "sync";func f(sleep int){};func main(){sleeps:=make([]int,2);var w sync.WaitGroup;w.Add(2);for i:=range 2{go func(){defer w.Done();sleeps[i]=i}()};w.Wait();println(sleeps[1])}`,
		"empty":          `import "sync";func main(){a:=make([]int,0);var w sync.WaitGroup;w.Add(0);for i:=range 0{go func(){defer w.Done();a[i]=7}()};w.Wait();println(len(a))}`,
		"post":           `func main(){n:=0;for j:=0;j<2;n++{N:=2;_ = N;j++};println(n)}`,
		"post_snake":     `func main(){keyID:=0;for j:=0;j<2;keyID++{key_id:=2;_ = key_id;j++};println(keyID)}`,
		"self":           `func main(){i:=1;for i:=0;i<i;i++{println(i)};println(i)}`,
		"after": `import "sync"
func main(){a:=make([]int,2);var w sync.WaitGroup;w.Add(2);for i:=range 2{go func(){defer w.Done();if i==0{};a[i]=i}()};w.Wait();println(a[1])}`,
		"fill": `import "sync"
func main(){a:=make([]int,1);var w sync.WaitGroup;w.Add(1);for i:=range 1{go func(){defer w.Done();a[i]=7}()};w.Wait();println(a[0])}`,
		"library": `func f(sleep int){};func main(){sleeps:=[]int{1};for i:=range sleeps{println(sleeps[i]+1)}}`,
		"helper": `import ("os";"fmt")
func main(){fileErrors:=[]int{1};for i:=range fileErrors{fmt.Println(fileErrors[i]);if err:=os.Remove("absent");err!=nil{fmt.Println(err)}}}`,
		"sibling": `import ("os";"fmt")
func f(fileError int){};func main(){fileErrors:=[]int{1};for i:=range fileErrors{fmt.Println(fileErrors[i]);if err:=os.Remove("absent");err!=nil{fmt.Println(err)}}}`,
		"module": `import "example.org/review/enum";func main(){println(enum.Count())}`,
	} {
		t.Run(name, func(t *testing.T) {
			files := map[string]string{"go.mod": "module example.org/review\n\ngo 1.27\n", "main.go": "package main\n" + src}
			if name == "module" {
				files["enum/v.go"] = `package enum;import("fmt";"os");func Count()int{if err:=os.Remove("absent");err!=nil{fmt.Println(err)};return 8}`
			}
			plainProgramsMatchGo(t, map[string]string{name: writeModule(t, files)}, "dev")
		})
	}
}

func TestPlainReviewReasons(t *testing.T) {
	for _, c := range []struct{ source, want, wrong string }{
		{`import "encoding/json";func main(){var a json.RawMessage;b:=a;_=b}`, "a list or map is passed, copied or kept", ""},
		{`import "fmt";func main(){_=fmt.Sprint(1)}`, "it uses fmt.Sprint", "how much was printed"},
		{`import "sync";func main(){var w sync.WaitGroup;w.Add(1);for i:=range 1{go func(){defer w.Done();println(i)}()};w.Wait()}`, "it starts a goroutine", "isn't waited for"},
		{`import "sync";func main(){a:=make([]int,2);var w sync.WaitGroup;w.Add(2);for i:=range 2{go func(){defer w.Done();k:=i;for k:=0;k<k;k++{a[i]++};a[i]+=k}()};w.Wait();println(a[1])}`, "a worker has a loop whose end is not known", "isn't waited for"},
	} {
		dir := writeModule(t, map[string]string{"go.mod": "module example.org/review\n\ngo 1.27\n", "main.go": "package main\n" + c.source})
		err := writeProgram(dir, filepath.Join(t.TempDir(), "out"), nil, oneOfEach[:1], false)
		if err == nil || !strings.Contains(err.Error(), c.want) || c.wrong != "" && strings.Contains(err.Error(), c.wrong) {
			t.Errorf("%s: %v", c.source, err)
		}
	}
}

func TestPlainPackageTextChange(t *testing.T) {
	src := writeModule(t, map[string]string{
		"go.mod": "module example.org/letters\n\ngo 1.27\n",
		"sign/sign.go": `package sign
import "strings"
var Name="plain"
func Upper()string{return strings.ToUpper(Name)}`,
		"main.go": `package main
import ("fmt";"example.org/letters/sign")
func main(){sign.Name="é";fmt.Println(sign.Upper())}`,
	})
	err := writeProgram(src, filepath.Join(t.TempDir(), "out"), nil, oneOfEach[:1], false)
	if err == nil || !strings.Contains(err.Error(), "a package variable is changed") {
		t.Fatal(err)
	}
}
