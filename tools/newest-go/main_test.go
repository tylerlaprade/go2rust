package main

import (
	"os"
	"path/filepath"
	"strings"
	"testing"
)

func TestOnlyANewerLanguageVersionIsReported(t *testing.T) {
	published := []string{"go1.27.5", "go1.26.12", "go1.27rc3", "go1.9.7"}
	for _, c := range []struct {
		current string
		more    []string
		want    string
	}{
		{"go1.27", nil, ""},
		{"go1.27.1", nil, ""},
		{"go1.26", nil, "go1.27.5"},
		{"go1.27", []string{"go1.28rc1"}, "go1.28rc1"},
		{"go1.27", []string{"go1.28rc1", "go1.28rc2"}, "go1.28rc2"},
		{"go1.27", []string{"go1.28.0", "go1.28rc2"}, "go1.28.0"},
		{"go1.28", []string{"go1.28rc1"}, ""},
	} {
		if got := newerRelease(c.current, append(c.more, published...)); got != c.want {
			t.Errorf("from %s with %v: %q, not %q", c.current, c.more, got, c.want)
		}
	}
}

func TestMoveChangesGoModAndTheAcceptedRelease(t *testing.T) {
	root := t.TempDir()
	release := filepath.Join(root, "cmd", "go2rust-rules", "release.go")
	if err := os.MkdirAll(filepath.Dir(release), 0o755); err != nil {
		t.Fatal(err)
	}
	committed, err := os.ReadFile("../../cmd/go2rust-rules/release.go")
	if err != nil {
		t.Fatal(err)
	}
	for path, text := range map[string]string{release: string(committed), filepath.Join(root, "go.mod"): "module moved\n\ngo 1.27\n"} {
		if err := os.WriteFile(path, []byte(text), 0o644); err != nil {
			t.Fatal(err)
		}
	}
	if err := moveTo(root, "go1.28rc1"); err != nil {
		t.Fatal(err)
	}
	for path, want := range map[string]string{release: `const goRelease = "go1.28rc1"`, filepath.Join(root, "go.mod"): "go 1.28rc1"} {
		got, err := os.ReadFile(path)
		if err != nil {
			t.Fatal(err)
		}
		if !strings.Contains(string(got), want+"\n") {
			t.Errorf("%s has no line %q:\n%s", path, want, got)
		}
	}
	if err := moveTo(root, "1.28"); err == nil {
		t.Error("a version without go before it was accepted")
	}
}
