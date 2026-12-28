package main

import (
	"bytes"
	"os"
	"os/exec"
	"path/filepath"
	"runtime"
	"testing"
)

func writePlain(t *testing.T, main string) (files map[string]string, src string) {
	t.Helper()
	src = writeModule(t, map[string]string{"go.mod": "module app\n\ngo 1.27\n", "main.go": main})
	m, err := moduleAt(src)
	if err != nil {
		t.Fatal(err)
	}
	files, err = plainProgram(src, m)
	if err != nil {
		t.Fatal(err)
	}
	return files, src
}

func TestAProgramThatNeedsNoLibraryIsPlainRust(t *testing.T) {
	const manifest = "[package]\nname = \"app\"\nversion = \"0.1.0\"\nedition = \"2024\"\n"
	for name, c := range map[string]struct{ main, manifest, rust string }{
		"hello": {`package main

import "fmt"

func main() {
	fmt.Println("Hello, World!")
}
`, manifest, `fn main() {
    println!("Hello, World!");
}
`},
		"loop": {`package main

import "fmt"

func main() {
	sum := 0
	for i := 1; i <= 10; i++ {
		sum += i * i
	}
	fmt.Println("sum", sum)
}
`, manifest + "\n[profile.dev]\noverflow-checks = false\n", `fn main() {
    let mut sum: isize = 0;
    let mut i: isize = 1;
    while i <= 10 {
        sum += i * i;
        i += 1;
    }
    println!("sum {sum}");
}
`},
	} {
		files, _ := writePlain(t, c.main)
		if files["src/main.rs"] != c.rust || files["Cargo.toml"] != c.manifest {
			t.Errorf("%s is\n%s\n%s\nwant\n%s\n%s", name, files["Cargo.toml"], files["src/main.rs"], c.manifest, c.rust)
		}
	}
}

func TestPlainProgramsPrintWhatGoPrints(t *testing.T) {
	folders, err := filepath.Glob("testdata/plain/*.go")
	if err != nil || len(folders) == 0 {
		t.Fatal("no programs in testdata/plain", err)
	}
	target := t.TempDir()
	for _, program := range folders {
		main, err := os.ReadFile(program)
		if err != nil {
			t.Fatal(err)
		}
		files, src := writePlain(t, string(main))
		if files == nil {
			t.Errorf("%s keeps the library", program)
			continue
		}
		native := exec.Command("go", "run", ".")
		native.Dir = src
		want, err := native.Output()
		if err != nil {
			t.Fatal(err)
		}
		out := t.TempDir()
		if err := installPlain(files, out); err != nil {
			t.Fatal(err)
		}
		for profile, folder := range map[string]string{"dev": "debug", "release": "release"} {
			build := exec.Command("cargo", "build", "--quiet", "--profile", profile, "--target-dir", target)
			build.Dir = out
			if said, err := build.CombinedOutput(); err != nil || len(said) > 0 {
				t.Errorf("cargo build of %s for %s: %v, printed\n%s", program, profile, err, said)
				continue
			}
			built := filepath.Join(target, folder, "app")
			if runtime.GOOS == "windows" {
				built += ".exe"
			}
			got, err := exec.Command(built).Output()
			if err != nil || !bytes.Equal(got, want) {
				t.Errorf("%s printed %q (%v) in %s, Go %q", program, got, err, profile, want)
			}
		}
	}
}

func TestAProgramKeepsTheLibraryItNeeds(t *testing.T) {
	const start = "package main\n\nimport \"fmt\"\n\n"
	for name, main := range map[string]string{
		"a float":                         start + "func main() {\n\tx := 1e21\n\tfmt.Println(x)\n}\n",
		"a division":                      start + "func div(a, b int) int { return a / b }\n\nfunc main() { fmt.Println(div(1, 2)) }\n",
		"a shift":                         start + "func shl(a int, n uint) int { return a << n }\n\nfunc main() { fmt.Println(shl(1, 64)) }\n",
		"a function that calls itself":    start + "func depth(n int) int {\n\tif n == 0 {\n\t\treturn 0\n\t}\n\treturn 1 + depth(n-1)\n}\n\nfunc main() { fmt.Println(depth(1000000)) }\n",
		"functions that call each other":  start + "func a(n int) {\n\tif n > 0 {\n\t\tb(n - 1)\n\t}\n}\n\nfunc b(n int) { a(n) }\n\nfunc main() {\n\ta(1)\n\tfmt.Println()\n}\n",
		"overflow Rust works out":         start + "func main() {\n\tx := 9223372036854775807\n\tx += 1\n\tfmt.Println(x)\n}\n",
		"overflow of a small type":        start + "func main() {\n\tx := uint8(200)\n\tx += 100\n\tfmt.Println(x)\n}\n",
		"a multiplied constant":           start + "func main() {\n\tx := 3000000000\n\tx *= x\n\tx *= x\n\tfmt.Println(x)\n}\n",
		"a negative number made unsigned": start + "func main() {\n\tx := -1\n\ty := uint(x)\n\ty += 1\n\tfmt.Println(y)\n}\n",
		"an unsigned number below zero":   start + "func main() {\n\tx := uint(0)\n\tx--\n\tfmt.Println(x)\n}\n",
		"text that isn't valid":           start + "func main() { fmt.Println(\"\\xff\") }\n",
		"a name Rust warns about":         start + "func addOne(n int) int { return n + 1 }\n\nfunc main() { fmt.Println(addOne(1)) }\n",
		"a function nothing calls":        start + "func spare() {}\n\nfunc main() { fmt.Println() }\n",
		"a value written over":            start + "func main() {\n\tx := 1\n\tx = 2\n\tfmt.Println(x)\n}\n",
		"a value left at the end":         start + "func main() {\n\tx := 1\n\tfmt.Println(x)\n\tx++\n}\n",
		"a value left before a return":    start + "func f(n int) int {\n\tif n > 1 {\n\t\tn = 0\n\t\treturn 1\n\t}\n\treturn n\n}\n\nfunc main() { fmt.Println(f(2)) }\n",
		"a value written over in a loop":  start + "func main() {\n\tx := 0\n\tfor i := 0; i < 3; i++ {\n\t\tx = i\n\t\tfmt.Println(x)\n\t}\n}\n",
		"an argument written over":        start + "func f(n int) int {\n\tn = 2\n\treturn n\n}\n\nfunc main() { fmt.Println(f(1)) }\n",
		"a parameter nothing uses":        start + "func f(n int) {}\n\nfunc main() {\n\tf(1)\n\tfmt.Println()\n}\n",
		"a statement that never runs":     start + "func f() int {\n\treturn 1\n\tfmt.Println()\n\treturn 2\n}\n\nfunc main() { fmt.Println(f()) }\n",
		"a type's limit":                  start + "func f(n uint8) bool { return n >= 0 }\n\nfunc main() { fmt.Println(f(1)) }\n",
		"a changed standard output":       "package main\n\nimport (\n\t\"fmt\"\n\t\"os\"\n)\n\nfunc main() {\n\tos.Stdout = os.Stderr\n\tfmt.Println(1)\n}\n",
		"a println of the program's own":  "package main\n\ntype printer struct{}\n\nfunc (printer) Println(...any) {}\n\nvar fmt printer\n\nfunc main() { fmt.Println(1) }\n",
		"a result of Println":             start + "func main() {\n\tn, _ := fmt.Println(1)\n\tfmt.Println(n)\n}\n",
		"a directive":                     start + "//go:noinline\nfunc f() {}\n\nfunc main() {\n\tf()\n\tfmt.Println()\n}\n",
	} {
		if files, _ := writePlain(t, main); files != nil {
			t.Errorf("%s: written without the library:\n%s", name, files["src/main.rs"])
		}
	}
}
