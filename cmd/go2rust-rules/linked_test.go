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
	err := run(src, t.TempDir(), "../../rt", t.TempDir(), []string{"linux/amd64"}, true)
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
	if err := run(src, out, "../../rt", t.TempDir(), []string{"windows/amd64"}, true); err != nil {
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

func TestEmbeddedZonesFromATagAreReadyBeforeTheProgram(t *testing.T) {
	src, out, cache := t.TempDir(), t.TempDir(), t.TempDir()
	for name, text := range map[string]string{
		"go.mod":         "module zones\n\ngo 1.24\n",
		"early/early.go": "package early\n\nimport \"time\"\n\nvar Zone, Err = time.LoadLocation(\"Asia/Tokyo\")\n",
		"main.go":        "package main\n\nimport \"zones/early\"\n\nfunc main() { println(early.Zone.String()) }\n",
	} {
		file := filepath.Join(src, name)
		if err := os.MkdirAll(filepath.Dir(file), 0o755); err != nil {
			t.Fatal(err)
		}
		if err := os.WriteFile(file, []byte(text), 0o644); err != nil {
			t.Fatal(err)
		}
	}
	t.Setenv("GOFLAGS", "-tags=timetzdata")
	if err := run(src, out, "../../rt", cache, []string{"linux/amd64"}, true); err != nil {
		t.Fatal(err)
	}
	roots, _ := filepath.Glob(filepath.Join(cache, "*", "go_zones_early", "lib.rs"))
	if len(roots) != 1 {
		t.Fatalf("the cache has %v, want one crate for zones/early", roots)
	}
	text, err := os.ReadFile(roots[0])
	if err != nil {
		t.Fatal(err)
	}
	_, inits, _ := strings.Cut(string(text), "pub fn init()")
	clock, zones, own := strings.Index(inits, "go_time::init();"), strings.Index(inits, "go_time_tzdata::init();"), strings.Index(inits, "init_Zone")
	if clock < 0 || zones < clock || own < zones {
		t.Errorf("zones/early starts with %s, want time, then the embedded zones, then its own variables", inits)
	}
}

func TestLinkedVariables(t *testing.T) {
	const program = "package main\n\nimport (\n\t\"program/user\"\n\t\"program/owner\"\n)\n\nfunc main() { println(user.Shared(), owner.Shared()) }\n"
	for _, test := range []struct{ name, user, elsewhere, owner, stopsWith, translatedTo string }{
		{
			name:         "a directive in another file",
			user:         "var shared int",
			elsewhere:    "//go:linkname shared program/owner.shared",
			owner:        "var shared = 41",
			translatedTo: "gort::go::reshape::<Ptr<isize>, _>(owner::shared())",
		},
		{
			name:      "a value for another package's variable",
			user:      "//go:linkname shared program/owner.shared\nvar shared = 41",
			owner:     "var shared int",
			stopsWith: "program/user gives the variable program/owner.shared its value through a linkname",
		},
		{
			name:      "a variable that its package does not declare",
			user:      "//go:linkname shared program/owner.missing\nvar shared int",
			owner:     "var shared int",
			stopsWith: "program/user uses the variable program/owner.missing through a linkname, but program/owner does not declare it",
		},
		{
			name:      "a variable of a package outside the program",
			user:      "//go:linkname shared program/absent.shared\nvar shared int",
			owner:     "var shared int",
			stopsWith: "program/user uses the variable program/absent.shared through a linkname, which go2rust cannot translate in a program that does not import program/absent",
		},
	} {
		t.Run(test.name, func(t *testing.T) {
			src := t.TempDir()
			const shared = "\n\nfunc Shared() int { return shared }\n"
			for name, text := range map[string]string{
				"go.mod":         "module program\n\ngo 1.27\n",
				"main.go":        program,
				"user/user.go":   "package user\n\nimport _ \"unsafe\"\n\n" + test.user + shared,
				"user/links.go":  "package user\n\nimport _ \"unsafe\"\n\n" + test.elsewhere + "\n",
				"owner/owner.go": "package owner\n\n" + test.owner + shared,
			} {
				file := filepath.Join(src, name)
				if err := os.MkdirAll(filepath.Dir(file), 0o755); err != nil {
					t.Fatal(err)
				}
				if err := os.WriteFile(file, []byte(text), 0o644); err != nil {
					t.Fatal(err)
				}
			}
			cache := t.TempDir()
			err := run(src, t.TempDir(), "../../rt", cache, []string{"linux/amd64"}, true)
			if test.stopsWith != "" {
				if err == nil || !strings.Contains(err.Error(), test.stopsWith) {
					t.Errorf("stopped with %v, want %s", err, test.stopsWith)
				}
				return
			}
			if err != nil {
				t.Fatal(err)
			}
			if text := translationOf(t, cache, "go_program_user"); !strings.Contains(text, test.translatedTo) {
				t.Errorf("missing %s in %s", test.translatedTo, text)
			}
		})
	}
}

func translationOf(t *testing.T, dir, crate string) string {
	var text strings.Builder
	err := filepath.WalkDir(dir, func(path string, d os.DirEntry, err error) error {
		if err == nil && strings.Contains(path, crate) && strings.HasSuffix(path, ".rs") {
			var file []byte
			file, err = os.ReadFile(path)
			text.Write(file)
		}
		return err
	})
	if err != nil {
		t.Fatal(err)
	}
	return text.String()
}
