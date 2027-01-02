package main

import (
	"cmp"
	"os"
	"os/exec"
	"path/filepath"
	"runtime"
	"strings"
	"testing"
)

func TestPlainProgramFindsItself(t *testing.T) {
	inGo, inRust := bothPrograms(t, "paths", "beside")
	const name = "prog.exe"
	root := t.TempDir()
	real := filepath.Join(root, "real")
	for _, below := range []string{"sub", "next"} {
		if err := os.MkdirAll(filepath.Join(real, below), 0o755); err != nil {
			t.Fatal(err)
		}
	}
	whole, err := filepath.EvalSymlinks(root)
	if err != nil {
		t.Fatal(err)
	}
	other := filepath.Join(root, "other")
	if err := os.Mkdir(other, 0o755); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(filepath.Join(other, name), nil, 0o755); err != nil {
		t.Fatal(err)
	}
	link := filepath.Join(root, "link")
	linked := os.Symlink(real, link) == nil
	for _, start := range []struct {
		name, path, dir string
		env             []string
		link            bool
		called          string
	}{
		{"by its whole path", filepath.Join(real, name), root, nil, false, ""},
		{"from its folder", "./" + name, real, nil, false, ""},
		{"from above", "real/" + name, root, nil, false, ""},
		{"from below", "../" + name, filepath.Join(real, "sub"), nil, false, ""},
		{"by a long way", "./sub/.././/" + name, real, nil, false, ""},
		{"from a linked folder", "./" + name, link, nil, true, ""},
		{"through a linked folder", "link/" + name, root, nil, true, ""},
		{"with another folder in PWD", "./" + name, real, []string{"PWD=" + root}, false, ""},
		{"from below with the next folder in PWD", "../" + name, filepath.Join(real, "sub"), []string{"PWD=" + filepath.Join(real, "next")}, false, ""},
		{"with a relative PWD", "./" + name, real, []string{"PWD=."}, false, ""},
		{"without PWD", "./" + name, real, []string{"HOME=" + root}, false, ""},
		{"by a link to it", "./linked.exe", root, nil, true, ""},
		{"called by another path", "./" + name, link, nil, true, "./missing/" + name},
		{"called by another program's path", "./" + name, link, nil, true, "../other/" + name},
		{"called by its name alone", "./" + name, link, nil, true, name},
	} {
		t.Run(start.name, func(t *testing.T) {
			if start.link && !linked {
				t.Skip("this system lets the test make no links")
			}
			var printed, diagnostics [2]string
			for i, program := range []string{inGo, inRust} {
				data, err := os.ReadFile(program)
				if err != nil {
					t.Fatal(err)
				}
				if err := os.WriteFile(filepath.Join(real, name), data, 0o755); err != nil {
					t.Fatal(err)
				}
				if start.link {
					os.Remove(filepath.Join(root, "linked.exe"))
					if err := os.Symlink(filepath.Join(real, name), filepath.Join(root, "linked.exe")); err != nil {
						t.Fatal(err)
					}
				}
				run := &exec.Cmd{Path: start.path, Args: []string{cmp.Or(start.called, start.path)}, Dir: start.dir, Env: start.env}
				var stderr strings.Builder
				run.Stderr = &stderr
				out, err := run.Output()
				if err != nil {
					t.Fatalf("%v\n%s\n%s", err, out, stderr.String())
				}
				printed[i], diagnostics[i] = string(out), stderr.String()
			}
			if runtime.GOOS == "darwin" && !filepath.IsAbs(start.path) {
				physical := strings.NewReplacer(root, whole)
				if start.dir == link {
					physical = strings.NewReplacer(link, whole+"/real", root, whole)
				}
				printed[0] = physical.Replace(printed[0])
				diagnostics[0] = physical.Replace(diagnostics[0])
			}
			if runtime.GOOS == "linux" {
				program := filepath.Join(whole, "real", name)
				printed[0] = strings.Replace(printed[0], "still "+program+"\n", "still "+program+" (deleted)\n", 1)
			}
			if !samePlainOutput(printed[0], printed[1]) || !samePlainOutput(diagnostics[0], diagnostics[1]) {
				t.Errorf("expected stdout %q stderr %q, Rust printed stdout %q stderr %q", printed[0], diagnostics[0], printed[1], diagnostics[1])
			}
		})
	}
	if runtime.GOOS == "darwin" && linked {
		t.Run("parent of a linked folder", func(t *testing.T) {
			if err := os.Symlink(filepath.Join(real, "sub"), filepath.Join(root, "below")); err != nil {
				t.Fatal(err)
			}
			for _, program := range []string{inGo, inRust} {
				data, err := os.ReadFile(program)
				if err != nil {
					t.Fatal(err)
				}
				if err := os.WriteFile(filepath.Join(real, name), data, 0o755); err != nil {
					t.Fatal(err)
				}
				run := exec.Command("below/../" + name)
				run.Dir = root
				out, err := run.Output()
				if err != nil {
					t.Fatal(err)
				}
				_, rest, ok := strings.Cut(string(out), "\nbefore ")
				path, _, found := strings.Cut(rest, "/in.txt: beside the program\n")
				if !ok || !found {
					t.Fatalf("%s did not read its file: %q", program, out)
				}
				want := whole
				if program == inRust {
					want = filepath.Join(whole, "real")
				}
				if got, err := filepath.EvalSymlinks(path); err != nil || got != want {
					t.Errorf("%s read in %q, want %q: %v", program, got, want, err)
				}
			}
		})
	}
}
