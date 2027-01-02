package main

import (
	"fmt"
	"io/fs"
	"maps"
	"os"
	"os/exec"
	"path/filepath"
	"runtime"
	"slices"
	"strings"
	"testing"
)

func TestPlainProgramReadsItsEnvironment(t *testing.T) {
	targets := []string{
		"", "a", "a/b/c", "a//b/", "a/b/.", "./a", "a/../b/c", "../a/b", ".", "..", "/", "input", "input/", "input/x", "input/x/y",
		"made", "made/", "made/x", "made/./x/y", "closed/x/y", "link", "link/", "link/x", "lost", "lost/", "lost/x",
		"é/ü", "a b/c", strings.Repeat("n", 300), strings.Repeat("n", 300) + "/x", strings.Repeat(strings.Repeat("d", 40)+"/", 8) + "end",
	}
	if runtime.GOOS == "windows" {
		targets = append(targets, `a\b\c`, `a\/b`, "NUL", "nul/x", "CON", `\\.\NUL`, "a:b/c", "C:", "C:rel/x", `C:\`, "C:/", `made\`, `link\`, "a?/b", `\\?\C:\`, "a./b ", `\\nowhere\share\x`)
	} else {
		targets = append(targets, "x\xff/y/z", "\xfe", `a\b/c`, "a:b/c", "/dev/null", "/dev/null/x", "é\xff/ü")
	}
	windowsDevices := []string{"NUL", "CON", `\\.\NUL`}
	for _, name := range []string{"saves", "folders", "arguments", "fixed", "names", "logged", "asked", "one_folder", "passed_errors", "text_paths"} {
		inGo, inRust := bothPrograms(t, "environment", name)
		for _, target := range targets {
			for _, text := range []string{"", "plain", "é\n"} {
				if name == "names" && target != "" || (name == "fixed" || name == "passed_errors" || name == "text_paths") && target+text != "" || (name == "folders" || name == "arguments" || name == "asked" || name == "one_folder") && text != "" {
					continue
				}
				if name == "asked" && runtime.GOOS == "windows" && slices.Contains(windowsDevices, target) {
					continue
				}
				if name == "one_folder" && target == "CON" {
					continue
				}
				t.Run(fmt.Sprintf("%s with %q and %q", name, target, text), func(t *testing.T) {
					env := []string{"TARGET=" + target, "TEXT=" + text, "EMPTY=", "EQUALS=ONE=TWO", "SystemRoot=" + os.Getenv("SystemRoot")}
					want, got := leavesBehind(t, inGo, env), leavesBehind(t, inRust, env)
					for _, stream := range []string{"/printed", "/stderr"} {
						if samePlainOutput(want[stream], got[stream]) {
							delete(want, stream)
							delete(got, stream)
						}
					}
					if !maps.Equal(want, got) {
						t.Errorf("Go left\n%q\nand Rust left\n%q", want, got)
					}
				})
			}
		}
	}
}

func leavesBehind(t *testing.T, program string, env []string) map[string]string {
	t.Helper()
	root, err := os.MkdirTemp(t.TempDir(), "")
	if err != nil {
		t.Fatal(err)
	}
	dir := filepath.Join(root, "in")
	for _, folder := range []string{"made", "closed"} {
		if err := os.MkdirAll(filepath.Join(dir, folder), 0o755); err != nil {
			t.Fatal(err)
		}
	}
	if err := os.WriteFile(filepath.Join(dir, "input"), []byte("here"), 0o600); err != nil {
		t.Fatal(err)
	}
	os.Symlink("made", filepath.Join(dir, "link"))
	os.Symlink("nowhere", filepath.Join(dir, "lost"))
	if err := os.Chmod(filepath.Join(dir, "closed"), 0o500); err != nil {
		t.Fatal(err)
	}
	run := exec.Command(program, strings.TrimPrefix(env[0], "TARGET="))
	run.Dir, run.Env = dir, env
	var stderr strings.Builder
	run.Stderr = &stderr
	printed, exit, err := ran(run)
	if err != nil {
		t.Fatal(err)
	}
	left := map[string]string{"/printed": printed, "/stderr": stderr.String(), "/exit": fmt.Sprint(exit)}
	err = filepath.WalkDir(root, func(path string, entry fs.DirEntry, err error) error {
		if err != nil {
			return err
		}
		info, err := entry.Info()
		if err != nil {
			return err
		}
		below, err := filepath.Rel(root, path)
		if err != nil {
			return err
		}
		left[below] = info.Mode().String()
		if info.Mode().IsRegular() {
			text, err := os.ReadFile(path)
			if err != nil {
				return err
			}
			left[below] += " " + string(text)
		}
		return nil
	})
	if err != nil {
		t.Fatal(err)
	}
	return left
}

const pathFromStem = "func use(stem string) {\n\tBODY\n}\n\nfunc main() { use(\"page\") }"

var pathHolders = []holder{
	{name: "path parameter", program: "func use(name string) {\n\tBODY\n}\n\nfunc main() { use(\"page.txt\") }", value: "name", field: "name"},
	{name: "path field", program: "type page struct{ name string }\n\nfunc main() {\n\tp := page{\"page.txt\"}\n\tBODY\n}", value: "p.name", field: "p.name"},
	{name: "path in a list", program: "func use(name string) {\n\tnames := []string{name}\n\tBODY\n}\n\nfunc main() { use(\"page.txt\") }", value: "names[0]", field: "names[0]"},
	{name: "joined path", program: pathFromStem, value: `stem + ".txt"`, field: "stem"},
	{name: "formatted path", program: pathFromStem, value: `fmt.Sprintf("%s.txt", stem)`, field: "stem"},
}

const preparePath = `if err := os.WriteFile("page.txt", []byte("hello"), 0600); err != nil { fmt.Println(err); return }; `
const createPath = `file, err := os.Create(VALUE); if err != nil { fmt.Println(err); return }; defer file.Close(); `
const writePath = `if _, err := file.WriteString("x"); err != nil { fmt.Println(err) }`

var pathUses = []heldUse{
	{"open", preparePath + `file, err := os.Open(VALUE); if err != nil { fmt.Println(err); return }; defer file.Close(); fmt.Println("open")`},
	{"write", `if err := os.WriteFile(VALUE, []byte("hello"), 0600); err != nil { fmt.Println(err) }`},
	{"remove", `if err := os.Remove(VALUE); err != nil { fmt.Println(err) }`},
	{"change after opening", createPath + `FIELD = "other"; fmt.Println(VALUE); ` + writePath},
	{"hide after opening", createPath + `if len(os.Args) > 0 { name := "hidden"; fmt.Println(name); ` + writePath + ` }`},
}
