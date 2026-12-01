package main

import (
	"os"
	"path/filepath"
	"strings"
	"testing"
)

// A named type that is not a struct is registered when a package of the
// program boxes it, by each way of boxing, so another package that cannot
// name it prints, copies and compares it (#506,
// dependency_local_types_in_interfaces).
func TestProgramNamedScalarsAreRegisteredWhereBoxed(t *testing.T) {
	tempDir := t.TempDir()
	writeTestFile(t, filepath.Join(tempDir, "go.mod"), "module example.com/deplocal\n\ngo 1.22\n")
	writeTestFile(t, filepath.Join(tempDir, "dep", "dep.go"), `package dep

import "fmt"

func Show(v any) string { return fmt.Sprint(v) }

func Weight() any {
	type Wmode int
	return Wmode(3)
}

func Mixed() []any {
	type Label string
	return []any{Label("lab")}
}

func Keep(v any) []any {
	type Flag bool
	return append([]any{v}, Flag(true))
}

func Convert() any {
	type unit uint
	return any(unit(5))
}

type codeErr int

func (c codeErr) Error() string { return "code" }

func Code() any { return codeErr(1) }
`)
	writeTestFile(t, filepath.Join(tempDir, "main.go"), `package main

import (
	"fmt"

	"example.com/deplocal/dep"
	"time"
)

type ID int

func main() {
	fmt.Println(dep.Weight() == dep.Weight(), dep.Mixed(), dep.Keep(1), dep.Convert(), dep.Code())
	fmt.Println(dep.Show(ID(4)), dep.Show(time.Duration(1)))
}
`)
	generator := NewProjectGenerator([]string{filepath.Join(tempDir, "main.go")})
	if err := generator.Generate(); err != nil {
		t.Fatalf("Generate() error = %v", err)
	}
	mainRS := mustReadFile(t, filepath.Join(tempDir, "main.rs"))
	var depRS strings.Builder
	filepath.WalkDir(filepath.Join(tempDir, "vendor"), func(path string, entry os.DirEntry, err error) error {
		if err == nil && !entry.IsDir() && strings.Contains(path, "deplocal_dep") && strings.HasSuffix(path, ".rs") {
			depRS.WriteString(mustReadFile(t, path))
		}
		return nil
	})
	dep := depRS.String()
	for _, want := range []string{
		`go_register_any_runtime_type::<Wmode>("dep.Wmode"`,
		`go_register_any_runtime_type::<Label>("dep.Label"`,
		`go_register_any_runtime_type::<Flag>("dep.Flag"`,
		`go_register_any_runtime_type::<unit>("dep.unit"`,
		`Box::new(__typed.clone()) as Box<dyn Any`,
		`Some(|__left, __right| { let __l = __left.downcast_ref::<Wmode>()`,
	} {
		if !strings.Contains(dep, want) {
			t.Errorf("dep is missing %q:\n%s", want, dep)
		}
	}
	// A defined scalar error is copied, as an error too, with its Clone:
	// it has no __go_value_clone.
	codeStart := strings.Index(dep, `go_register_any_runtime_type::<codeErr>("dep.codeErr"`)
	if codeStart < 0 {
		t.Fatalf("dep registers codeErr:\n%s", dep)
	}
	codeRegistration := dep[codeStart:]
	codeRegistration = codeRegistration[:strings.Index(codeRegistration, "; Box::new(codeErr(")]
	if strings.Contains(codeRegistration, "__go_value_clone") || !strings.Contains(codeRegistration, "Some(|__value|") {
		t.Errorf("codeErr's registration copies it with Clone and converts it to an error:\n%s", codeRegistration)
	}
	if !strings.Contains(mainRS, `go_register_any_runtime_type::<ID>("main.ID"`) {
		t.Errorf("main registers its own ID when it boxes one:\n%s", mainRS)
	}
	if strings.Contains(mainRS, `go_register_any_runtime_type::<std::time::Duration>`) || strings.Contains(mainRS, `"time.Duration", |__value|`) {
		t.Errorf("a standard-library type is not registered:\n%s", mainRS)
	}
	if !strings.Contains(mainRS, "if let Some(__go_eq) = go_registered_any_eq(left, right) { return __go_eq; }") {
		t.Errorf("main compares registered types it cannot name:\n%s", mainRS)
	}
}

// A file of a package with several files registers a comparable type with
// the probe the package's helpers define, so it imports the probe and both
// of its traits (local_scalar_types_in_var_initializers_dependency).
func TestRegistrationProbeIsImportedIntoOtherFiles(t *testing.T) {
	names := strings.Join((&HelperTracker{needsAnyEqProbe: true}).ImportNames(), " ")
	for _, want := range []string{"GoAnyEqProbe", "GoAnyEqByPartialEq", "GoAnyEqUncomparable"} {
		if !strings.Contains(names, want) {
			t.Fatalf("the files of the package import %s: %s", want, names)
		}
	}
}
