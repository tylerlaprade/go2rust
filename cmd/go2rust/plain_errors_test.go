package main

import (
	"fmt"
	"path/filepath"
	"runtime"
	"strings"
	"testing"
)

var errorMakers = []string{
	`errors.New("fixed {text} 100%")`,
	`errors.New("")`,
	`errors.New(name)`,
	`errors.New("no " + name)`,
	`errors.New(fmt.Sprintf("%s has %d", name, n))`,
	`fmt.Errorf("fixed {text} 100%%")`,
	`fmt.Errorf("%s: %5d|%-4d|%t", name, n, n, n > 1)`,
}

var errorPasses = []string{
	`return MAKE(n, name)`,
	`if err := MAKE(n, name); err != nil { return err }; fmt.Println("passed"); return nil`,
	`err := MAKE(n, name); if err != nil { return err }; return nil`,
	`defer fmt.Println("deferred"); if err := MAKE(n, name); err != nil { return err }; return nil`,
	`if err := MAKE(n, name); err != nil { fmt.Println("saw", err); return err }; return nil`,
	`if err := MAKE(n, name); err != nil { return fmt.Errorf("pass: %w", err) }; return nil`,
	`if err := MAKE(n, name); err != nil { return fmt.Errorf("%v, %s", err, name) }; return nil`,
	`for i := range 3 { if err := MAKE(i+n, name); err != nil { return fmt.Errorf("%d: %s", i, err) } }; return nil`,
	`if err := MAKE(n, name); err == nil { return nil } else { return errors.New("again " + err.Error()) }`,
	`err := MAKE(n, name); if err != nil { fmt.Println("first", err) }; err = MAKE(n+1, name); if err != nil { return err }; return nil`,
}

var valuePasses = []string{
	`return MAKE(n, name)`,
	`v, err := MAKE(n, name); if err != nil { return 0, err }; return v + 1, nil`,
	`v, err := MAKE(n, name); if err != nil { return v, err }; v++; return v, nil`,
	`defer fmt.Println("deferred"); v, err := MAKE(n, name); if err != nil { return 0, err }; return v, nil`,
	`v, err := MAKE(n, name); if err != nil { return 0, fmt.Errorf("pass: %w", err) }; return v, nil`,
	`if v, err := MAKE(n, name); err == nil { return v, nil } else { return 0, fmt.Errorf("%s", err) }`,
	`sum := 0; for i := range 3 { v, err := MAKE(i+n, name); if err != nil { return sum, err }; sum += v }; return sum, nil`,
	`v, err := MAKE(n, name); if err != nil { return 0, err }; w, err := MAKE(n+1, name); if err != nil { return 0, fmt.Errorf("second: %w", err) }; return v + w, nil`,
}

var errorReads = []string{
	`if err := PASS(n, name); err != nil { fmt.Println("read", err) }`,
	`err := PASS(n, name); if err != nil { fmt.Printf("%v|%s\n", err, err.Error()) } else { fmt.Println("none") }`,
	`if err := PASS(n, name); err == nil { fmt.Println("none") } else { text := err.Error(); fmt.Println(len(text), text == name) }`,
	`if PASS(n, name) != nil { fmt.Println("bad") }`,
	`fmt.Println(PASS(n, name) == nil)`,
	`PASS(n, name); _ = PASS(n, name)`,
	`switch n { case 2: err := PASS(n, name); if err != nil { fmt.Println("case", err) }; default: fmt.Println("other") }`,
}

var valueReads = []string{
	`for i := range 3 { v, err := PASS(i, name); if err != nil { fmt.Println("read", err); continue }; fmt.Println(v) }`,
	`for i := range 3 { v, err := PASS(i, name); if err != nil { break }; fmt.Println(v) }`,
	`if v, err := PASS(n, name); err != nil { fmt.Println(err) } else { fmt.Println(v) }`,
	`if v, err := PASS(n, name); err == nil { fmt.Println(v) }`,
	`if _, err := PASS(n, name); err != nil { fmt.Println(err.Error() + "!") }`,
	`v, err := PASS(n, name); if err != nil { fmt.Println(err) } else { fmt.Println(v) }; fmt.Println("after")`,
	`v, err := PASS(n, name); if err == nil { fmt.Println(v) }; fmt.Println("after")`,
	`PASS(n, name); _, _ = PASS(n, name)`,
}

func errorTable() string {
	var b, calls strings.Builder
	b.WriteString("package main\n\nimport (\n\t\"errors\"\n\t\"fmt\"\n)\n")
	for i, maker := range errorMakers {
		fmt.Fprintf(&b, "\nfunc make%d(n int, name string) error {\nfmt.Println(\"made\", n)\nif n > 1 { return %s }\nreturn nil\n}\n", i, maker)
		fmt.Fprintf(&b, "\nfunc value%d(n int, name string) (int, error) {\nfmt.Println(\"made\", n)\nif n > 1 { return n, %s }\nreturn n * 10, nil\n}\n", i, maker)
		for _, kind := range []struct {
			name, result, maker string
			passes, reads       []string
		}{
			{"Error", "error", "make", errorPasses, errorReads},
			{"Value", "(int, error)", "value", valuePasses, valueReads},
		} {
			for j, pass := range kind.passes {
				name := fmt.Sprintf("%s%d%d", kind.name, i, j)
				fmt.Fprintf(&b, "\nfunc pass%s(n int, name string) %s {\n%s\n}\n", name, kind.result, strings.ReplaceAll(pass, "MAKE", fmt.Sprint(kind.maker, i)))
				fmt.Fprintf(&b, "\nfunc read%s(n int, name string) {\nfmt.Println(%q, n)\n", name, name)
				for _, read := range kind.reads {
					fmt.Fprintf(&b, "{\n%s\n}\n", strings.ReplaceAll(read, "PASS", "pass"+name))
				}
				b.WriteString("}\n")
				fmt.Fprintf(&calls, "read%s(n, \"näme\")\n", name)
			}
		}
	}
	return b.String() + "\nfunc main() {\nfor n := range 4 {\n" + calls.String() + "}\n}\n"
}

func TestPlainReturnedErrors(t *testing.T) {
	dir := filepath.Join(t.TempDir(), "p_table")
	if err := writeBelow(dir, "go.mod", []byte("module example.org/p_table\n\ngo 1.27\n")); err != nil {
		t.Fatal(err)
	}
	if err := writeBelow(dir, "main.go", []byte(errorTable())); err != nil {
		t.Fatal(err)
	}
	out := filepath.Join(t.TempDir(), "out")
	if printed, err := printedBy(t, func() error {
		return writeProgram(dir, out, nil, []string{runtime.GOOS + "/" + runtime.GOARCH}, false)
	}); err != nil {
		t.Fatal(printed, err)
	}
	for file, text := range readTree(t, out) {
		if strings.Contains(text, "Failure") || strings.Contains(text, "Option<") {
			t.Errorf("%s has a second kind of error", file)
		}
	}
	plainProgramsMatchGo(t, map[string]string{"table": dir}, "dev")
}
