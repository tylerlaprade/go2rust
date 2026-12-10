package rules

import (
	"go/types"
	"os"
	"path/filepath"
	"strings"
	"testing"

	"golang.org/x/tools/go/packages"
)

// TestRuntimeMethodKeys checks the method keys the runtime writes by
// hand, for the types it implements (reflect.Type, sync.Mutex, ...),
// against methodKey of the real Go declarations: a key spelled
// differently makes an interface assertion fail at run time.
func TestRuntimeMethodKeys(t *testing.T) {
	pkgs, err := packages.Load(&packages.Config{Mode: packages.NeedTypes | packages.NeedName}, "reflect", "internal/reflectlite", "sync")
	if err != nil {
		t.Fatal(err)
	}
	var rt strings.Builder
	files, _ := filepath.Glob("../rt/src/native/*.rs")
	for _, f := range files {
		b, err := os.ReadFile(f)
		if err != nil {
			t.Fatal(err)
		}
		rt.Write(b)
	}
	want := map[string][]string{
		"reflect":              {"Type", "Kind", "ChanDir", "StructTag"},
		"internal/reflectlite": {"Type"},
		"sync":                 {"Mutex", "RWMutex", "Locker"},
	}
	skip := map[string]bool{"Method": true, "MethodByName": true, "RLocker": true, "TryRLock": true}
	checked := 0
	for _, p := range pkgs {
		for _, name := range want[p.PkgPath] {
			obj := p.Types.Scope().Lookup(name)
			var ms []*types.Func
			if it, ok := obj.Type().Underlying().(*types.Interface); ok {
				for i := 0; i < it.NumMethods(); i++ {
					ms = append(ms, it.Method(i))
				}
			} else {
				mset := types.NewMethodSet(types.NewPointer(obj.Type()))
				for i := 0; i < mset.Len(); i++ {
					ms = append(ms, mset.At(i).Obj().(*types.Func))
				}
			}
			for _, m := range ms {
				if skip[m.Name()] || (!m.Exported() && p.PkgPath == "sync") {
					continue
				}
				checked++
				if key := methodKey(m); !strings.Contains(rt.String(), `"`+key+`"`) {
					t.Errorf("rt/src/native has no method key %q for %s.%s", key, p.PkgPath, name)
				}
			}
		}
	}
	if checked < 50 {
		t.Fatalf("checked only %d method keys: the packages did not load", checked)
	}
}
