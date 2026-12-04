package main

import (
	"os"
	"path/filepath"
	"strings"
	"testing"
)

// sync.OnceFunc, OnceValue and OnceValues are written in the stub crate
// with sync's hand-written tier: each returns a func value that calls the
// program's func once and gives every call its first result.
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
	for _, name := range []string{"once_func", "once_value", "once_values"} {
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
