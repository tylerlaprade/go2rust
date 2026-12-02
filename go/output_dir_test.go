package main

import (
	"os"
	"path/filepath"
	"strings"
	"testing"
)

// SetOutputPath writes main.rs, Cargo.toml and the vendor crates into the
// output directory and leaves the Go source's directory as it was, while
// the source still loads from where it is, inside its module.
func TestOutputPathWritesTheRustOutsideTheSource(t *testing.T) {
	sourceDir := t.TempDir()
	writeTestFile(t, filepath.Join(sourceDir, "go.mod"), "module example.com/output-dir\n\ngo 1.24\n")
	writeTestFile(t, filepath.Join(sourceDir, "main.go"), `package main

import (
	"fmt"
	"strings"
)

func main() {
	fmt.Println(strings.ToUpper("hi"))
}
`)
	writeTestFile(t, filepath.Join(sourceDir, "helpers.go"), `package main

func double(n int) int { return n * 2 }
`)
	outputDir := t.TempDir()
	generator := NewProjectGenerator([]string{filepath.Join(sourceDir, "helpers.go"), filepath.Join(sourceDir, "main.go")})
	generator.SetExternalPackageMode(ModeTranspile)
	generator.SetOutputPath(outputDir)
	if err := generator.Generate(); err != nil {
		t.Fatalf("Generate() error = %v", err)
	}

	for _, name := range []string{"main.rs", "helpers.rs", "Cargo.toml"} {
		if _, err := os.Stat(filepath.Join(outputDir, name)); err != nil {
			t.Errorf("output directory should hold %s: %v", name, err)
		}
	}
	sourceEntries, err := os.ReadDir(sourceDir)
	if err != nil {
		t.Fatalf("ReadDir(source) error = %v", err)
	}
	var sourceNames []string
	for _, entry := range sourceEntries {
		sourceNames = append(sourceNames, entry.Name())
	}
	if got := strings.Join(sourceNames, " "); got != "go.mod helpers.go main.go" {
		t.Errorf("the source directory should be left as it was; it holds %s", got)
	}
	cargo := mustReadFile(t, filepath.Join(outputDir, "Cargo.toml"))
	if !strings.Contains(cargo, "name = \""+SanitizeRustCrateName(filepath.Base(sourceDir))+"\"") {
		t.Errorf("the crate should keep the source directory's name:\n%s", cargo)
	}
}

// In stub mode a person completes external_stubs/<crate>/lib.rs by hand. With
// an output directory, that completed stub is carried into the output instead
// of a fresh TODO stub being written there.
func TestStubModeCarriesACompletedStubIntoTheOutput(t *testing.T) {
	sourceDir := t.TempDir()
	completed := "// completed by hand\npub fn answer() -> i64 { 42 }\n"
	writeTestFile(t, filepath.Join(sourceDir, "external_stubs", "example_com_answer", "lib.rs"), completed)
	outputDir := t.TempDir()

	if err := NewStubGenerator(sourceDir, outputDir).generateStub("example.com/answer", "answer"); err != nil {
		t.Fatalf("generateStub() error = %v", err)
	}
	if got := mustReadFile(t, filepath.Join(outputDir, "external_stubs", "example_com_answer", "lib.rs")); got != completed {
		t.Errorf("the output should hold the completed stub, got:\n%s", got)
	}
	if got := mustReadFile(t, filepath.Join(sourceDir, "external_stubs", "example_com_answer", "lib.rs")); got != completed {
		t.Errorf("the completed stub in the source should be left as it was, got:\n%s", got)
	}
}
