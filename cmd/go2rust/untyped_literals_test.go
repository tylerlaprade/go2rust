package main

import (
	"os"
	"path/filepath"
	"runtime"
	"testing"
)

func TestLiteralsThatLeaveOutTheirType(t *testing.T) {
	files := map[string]string{"go.mod": "module program\n\ngo 1.27\n"}
	for name, kept := range map[string]string{"main.go": "main.go", "typed.go": "typed.go", "untyped.go": "untyped.go.txt"} {
		text, err := os.ReadFile(filepath.Join("testdata", "untyped_literals", kept))
		if err != nil {
			t.Fatal(err)
		}
		files[name] = string(text)
	}
	src, out := writeModule(t, files), filepath.Join(t.TempDir(), "out")
	want, failure, exit := printedAndExit(t, src, "go", "run", ".")
	if exit != 0 || want == "" {
		t.Fatalf("go run exited %d and printed %q\n%s", exit, want, failure)
	}
	if _, err := printedBy(t, func() error {
		return runWhole(src, out, savedForTests, []string{runtime.GOOS + "/" + runtime.GOARCH}, false)
	}); err != nil {
		t.Fatal(err)
	}
	t.Parallel()
	if _, built, exit := printedAndExit(t, out, "cargo", "build", "--quiet", "--target-dir", "target"); exit != 0 {
		t.Fatalf("cargo build:\n%s", built)
	}
	if got, failure, exit := printedAndExit(t, out, filepath.Join(out, "target", "debug", "program")); exit != 0 || got != want {
		t.Errorf("exited %d and printed\n%s%s\nGo\n%s", exit, got, failure, want)
	}
}
