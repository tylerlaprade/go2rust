package main

import (
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"testing"
)

const vectorsOnly = "package vectors\n\nimport \"simd/archsimd\"\n\nfunc Lanes() int { return archsimd.Float32x4{}.Len() }\n"

func loadModule(t *testing.T, files map[string]string) error {
	t.Helper()
	dir := t.TempDir()
	files["go.mod"] = "module example.com/user\n\ngo 1.27\n"
	files["main.go"] = "package main\n\nimport \"example.com/user/vectors\"\n\nfunc main() { println(vectors.Lanes()) }\n"
	for name, text := range files {
		path := filepath.Join(dir, name)
		if err := os.MkdirAll(filepath.Dir(path), 0o755); err != nil {
			t.Fatal(err)
		}
		if err := os.WriteFile(path, []byte(text), 0o644); err != nil {
			t.Fatal(err)
		}
	}
	translators, _, err := planForTargets(dir, "", t.TempDir(), forLinux)
	if err != nil {
		return err
	}
	return translators[0].load()
}

func TestAnImportOfSIMDIsRefusedWithItsRoute(t *testing.T) {
	t.Setenv("PATH", os.Getenv("PATH"))
	t.Setenv("GOEXPERIMENT", "simd")
	err := loadModule(t, map[string]string{"vectors/vectors.go": vectorsOnly})
	want := "go2rust does not translate Go's simd packages yet: example.com/user imports example.com/user/vectors imports simd/archsimd"
	if err == nil || err.Error() != want {
		t.Fatalf("got  %v\nwant %s", err, want)
	}
}

func TestAPackageWithAPlainVersionUsesItInPlaceOfSIMD(t *testing.T) {
	t.Setenv("PATH", os.Getenv("PATH"))
	t.Setenv("GOEXPERIMENT", "")
	if err := loadModule(t, map[string]string{
		"vectors/simd.go":  "//go:build goexperiment.simdstable\n\n" + vectorsOnly,
		"vectors/plain.go": "//go:build !goexperiment.simdstable\n\npackage vectors\n\nfunc Lanes() int { return 4 }\n",
	}); err != nil {
		t.Fatal(err)
	}
}

func TestSIMDIsTurnedOffBesideThePersonsExperiments(t *testing.T) {
	want := "jsonv2"
	accepts := exec.Command("go", "env", "GOEXPERIMENT")
	accepts.Env = append(os.Environ(), "GOEXPERIMENT="+withoutSIMD)
	if accepts.Run() == nil {
		want += "," + withoutSIMD
	}
	t.Setenv("PATH", os.Getenv("PATH"))
	t.Setenv("GOEXPERIMENT", "jsonv2")
	for range 2 {
		if err := useRelease("."); err != nil {
			t.Fatal(err)
		}
		if got := strings.TrimSpace(os.Getenv("GOEXPERIMENT")); got != want {
			t.Fatalf("GOEXPERIMENT is %q, want %q", got, want)
		}
	}
}
