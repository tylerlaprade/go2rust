package main

import (
	"os"
	"path/filepath"
	"strings"
	"testing"
)

func TestLinkedPackageMissingFromTheProgram(t *testing.T) {
	src := t.TempDir()
	for name, text := range map[string]string{
		"go.mod":  "module zones\n\ngo 1.24\n",
		"main.go": "package main\n\nimport _ \"time/tzdata\"\n\nfunc main() {}\n",
	} {
		if err := os.WriteFile(filepath.Join(src, name), []byte(text), 0o644); err != nil {
			t.Fatal(err)
		}
	}
	err := run(src, t.TempDir(), "../../rt", t.TempDir(), []string{"linux/amd64"})
	if err == nil || !strings.Contains(err.Error(), "must import time too") {
		t.Errorf("a program with time/tzdata and without time: %v", err)
	}
}

func TestDynamicImportInitializesPointer(t *testing.T) {
	src := t.TempDir()
	for name, text := range map[string]string{
		"go.mod": "module system\n\ngo 1.27\n",
		"main.go": `package main
import "unsafe"

//go:cgo_import_dynamic main.entry GetCurrentProcessId%0 "kernel32.dll"
var entry unsafe.Pointer
func main() { println(entry != nil) }
`,
	} {
		if err := os.WriteFile(filepath.Join(src, name), []byte(text), 0o644); err != nil {
			t.Fatal(err)
		}
	}
	out := t.TempDir()
	if err := run(src, out, "../../rt", t.TempDir(), []string{"windows/amd64"}); err != nil {
		t.Fatal(err)
	}
	text, err := os.ReadFile(filepath.Join(out, "main_go.rs"))
	if err != nil {
		t.Fatal(err)
	}
	for _, want := range []string{`#[link(name = "kernel32")]`, `#[link_name = "GetCurrentProcessId"]`, "UPtr::from_addr("} {
		if !strings.Contains(string(text), want) {
			t.Errorf("missing %s in %s", want, text)
		}
	}
}
