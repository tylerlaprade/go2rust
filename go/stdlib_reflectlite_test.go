package main

import (
	"os"
	"path/filepath"
	"strings"
	"testing"
)

// context.WithValue asks reflectlite.TypeOf(key).Comparable(), and a context
// prints its keys' types with String (#622). The program registers the key
// types it boxes, gives a comparable struct key its ==, and context's calls
// go to type_of_dyn, which reads the registration.
func TestContextWithValueReadsTheKeysRegisteredType(t *testing.T) {
	dir := generateSourceIoProject(t, "example.com/ctx-value", `package main

import (
	"context"
	"fmt"
)

type ctxKey struct{ name string }

func main() {
	ctx := context.WithValue(context.Background(), ctxKey{"user"}, "ada")
	fmt.Println(ctx.Value(ctxKey{"user"}), ctx)
}
`)
	mainRS := mustReadFile(t, filepath.Join(dir, "main.rs"))
	if !strings.Contains(mainRS, `go_register_any_runtime_type::<ctxKey>("main.ctxKey"`) {
		t.Fatalf("main should register the key type it boxes:\n%s", mainRS)
	}
	if !strings.Contains(mainRS, "impl PartialEq for ctxKey") && !regexpDerivesPartialEq(mainRS, "ctxKey") {
		t.Fatalf("a struct context compares needs Go's ==:\n%s", mainRS)
	}
	var contextRS strings.Builder
	filepath.WalkDir(filepath.Join(dir, "vendor", "context"), func(path string, entry os.DirEntry, err error) error {
		if err == nil && !entry.IsDir() && strings.HasSuffix(path, ".rs") {
			contextRS.WriteString(mustReadFile(t, path))
		}
		return nil
	})
	if !strings.Contains(contextRS.String(), "reflectlite::type_of_dyn(") {
		t.Fatalf("context's reflectlite.TypeOf calls should go to type_of_dyn:\n%s", contextRS.String())
	}
	stubs := mustReadFile(t, filepath.Join(dir, "vendor", "go2rust_stdlib_stubs", "lib.rs"))
	for _, want := range []string{
		"pub fn type_of_dyn(__value: Option<&dyn Any>)",
		"go_any_runtime_ops_registry().lock().unwrap().get(&__value.type_id())",
		"Some((_, Some(__comparable))) => *__comparable,",
	} {
		if !strings.Contains(stubs, want) {
			t.Fatalf("stub crate should contain %q:\n%s", want, stubs)
		}
	}
	if strings.Contains(stubs, "reflectlite_Type.comparable bridge") {
		t.Fatalf("reflectlite.Type.Comparable should not be the panicking stub:\n%s", stubs)
	}
}

func regexpDerivesPartialEq(rust, structName string) bool {
	at := strings.Index(rust, "pub struct "+structName+" ")
	if at < 0 {
		return false
	}
	before := rust[:at]
	derive := strings.LastIndex(before, "#[derive(")
	return derive >= 0 && strings.Contains(before[derive:], "PartialEq")
}
