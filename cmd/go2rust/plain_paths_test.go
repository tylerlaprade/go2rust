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
			var printed [2]string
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
				out, err := run.CombinedOutput()
				if err != nil {
					t.Fatalf("%v\n%s", err, out)
				}
				printed[i] = string(out)
			}
			if runtime.GOOS == "darwin" && start.called != "" {
				printed[0] = strings.NewReplacer(link, whole+"/real", root, whole).Replace(printed[0])
			}
			if printed[0] != printed[1] {
				t.Errorf("Go printed\n%s\nand Rust printed\n%s", printed[0], printed[1])
			}
		})
	}
}
