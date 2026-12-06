package main

import (
	"os"
	"path/filepath"
	"strings"
	"testing"
)

// sync.OnceFunc is written in the stub crate with sync's hand-written tier:
// it returns a func value that calls the program's func once. The main
// package's OnceValue and OnceValues are copied from sync's Go source
// instead (stdlib_generic_inline.go), so each call returns its own copy of
// the first result.
func TestSyncOnceFuncsCallTheirFuncOnce(t *testing.T) {
	dir := generateSourceIoProject(t, "example.com/sync-once", `package main

import (
	"fmt"
	"sync"
)

func main() {
	f := sync.OnceFunc(func() { fmt.Println("once") })
	v := sync.OnceValue(func() int { return 7 })
	p := sync.OnceValues(func() (string, error) { return "x", nil })
	f()
	s, err := p()
	fmt.Println(v(), s, err)
}
`)
	// The stubs are in main.rs, or in the stub crate when a package is
	// translated from source.
	stubs := mustReadFile(t, filepath.Join(dir, "main.rs"))
	if crate, err := os.ReadFile(filepath.Join(dir, "vendor", "go2rust_stdlib_stubs", "lib.rs")); err == nil {
		stubs += string(crate)
	}
	mainRS := mustReadFile(t, filepath.Join(dir, "main.rs"))
	for _, name := range []string{"__sync__once_value__int", "__sync__once_values__string__error"} {
		if !strings.Contains(mainRS, "fn "+name+"(") {
			t.Fatalf("expected the copy %s of sync's Go source in main.rs:\n%s", name, mainRS)
		}
	}
	if strings.Contains(mainRS, "sync::once_value") {
		t.Fatalf("the main package should not call the once_value stubs:\n%s", mainRS)
	}
	for _, name := range []string{"once_func"} {
		start := strings.Index(stubs, "pub fn "+name+"<R: Clone")
		if start < 0 {
			t.Fatalf("expected a generic %s in the stub crate:\n%s", name, stubs)
		}
		body := stubs[start:]
		body = body[:strings.Index(body, "\n    }\n")]
		if !strings.Contains(body, "get_or_init(|| __f()).clone()") || strings.Contains(body, "panic!(") {
			t.Fatalf("%s should call its func once and clone the result:\n%s", name, body)
		}
	}
}
