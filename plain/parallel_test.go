package plain

import (
	"go/importer"
	"go/types"
	"strings"
	"testing"
)

func TestParallelRows(t *testing.T) {
	const start = `package main
import "sync"
func fill(a []int) []int {
 n:=len(a)
 out:=make([]int,n)
 var wg sync.WaitGroup
 wg.Add(n)
 for i:=range a {
  go func(i int) { defer wg.Done(); out[i]=a[i]+1 }(i)
 }
 wg.Wait()
 return out
}
func main(){result:=fill([]int{1,2});println(result[0])}
`
	capture := strings.NewReplacer("func(i int)", "func()", "}(i)", "}()").Replace(start)
	for _, test := range []struct {
		name, version, source string
		want                  bool
	}{
		{"argument", "go1.21", start, true},
		{"capture", "go1.22", capture, true},
		{"old capture", "go1.21", capture, false},
		{"deferred print", "go1.22", strings.Replace(start, "n:=len(a)", "defer println(1); n:=len(a)", 1), false},
		{"sleep", "go1.22", strings.NewReplacer(`import "sync"`, `import ("sync";"time")`, "out[i]=", "time.Sleep(1);out[i]=").Replace(start), false},
		{"read input", "go1.22", strings.NewReplacer(`import "sync"`, `import ("sync";"fmt")`, "out[i]=", "fmt.Scanln();out[i]=").Replace(start), false},
		{"lock", "go1.22", strings.Replace(start, "out[i]=", "var mu sync.Mutex;mu.Lock();mu.Unlock();out[i]=", 1), false},
		{"channel", "go1.22", strings.Replace(start, "out[i]=", "c:=make(chan int);out[i]=<-c;out[i]=", 1), false},
		{"spin", "go1.22", strings.Replace(start, "out[i]=", "for true {};out[i]=", 1), false},
		{"change the worker index", "go1.22", strings.Replace(start, "out[i]=", "i=0;out[i]=", 1), false},
		{"print in a callee", "go1.22", strings.NewReplacer("func fill", "func reported(x int) int {println(x);return x};func fill", "a[i]+1", "reported(a[i])").Replace(start), false},
		{"deferred removal", "go1.22", strings.NewReplacer(`import "sync"`, `import ("sync";"os")`, "n:=len(a)", `defer os.Remove("unused");n:=len(a)`).Replace(start), false},
		{"wait", "go1.22", strings.Replace(start, "out[i]=", "var other sync.WaitGroup;other.Wait();out[i]=", 1), false},
		{"other index", "go1.22", strings.Replace(start, "out[i]", "out[0]", 1), false},
		{"wrong count", "go1.22", strings.Replace(start, "wg.Add(n)", "wg.Add(n+1)", 1), false},
		{"print", "go1.22", strings.Replace(start, "out[i]=", "println(i); out[i]=", 1), false},
		{"change input", "go1.22", strings.Replace(start, "out[i]=", "a[i]++; out[i]=", 1), false},
	} {
		t.Run(test.name, func(t *testing.T) {
			out := Emit(checkedWith(t, types.Config{Importer: importer.Default(), GoVersion: test.version}, test.source))
			if !test.want {
				if len(out.Refusals) == 0 {
					t.Error(rendered(out))
				}
				return
			}
			if len(out.Refusals) > 0 {
				t.Fatal(out.Refusals)
			}
			for _, part := range []string{"available_parallelism()", ".chunks_mut(", ".div_ceil(", ".spawn(move ||"} {
				if !strings.Contains(rendered(out), part) {
					t.Errorf("missing %s in %s", part, rendered(out))
				}
			}
		})
	}
}

func TestParallelNames(t *testing.T) {
	const code = `package main
import "sync"
func main(){rows:=3;out:=make([]int,rows);var wg sync.WaitGroup;wg.Add(rows);for i:=range rows{go func(){defer wg.Done();out[i]=i+1}()};wg.Wait();println(out[1])}`
	out := Emit(checked(t, code))
	if len(out.Refusals) > 0 {
		t.Fatal(out.Refusals)
	}
	rust := onOneLine(rendered(out))
	for _, part := range []string{"let share =", "for (part, chunk) in out.chunks_mut(share).enumerate()", "for (i, item) in", "*item = i + 1;"} {
		if !strings.Contains(rust, part) {
			t.Errorf("missing %s in %s", part, rust)
		}
	}
}
