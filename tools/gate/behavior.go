package main

import (
	"bytes"
	"context"
	"errors"
	"fmt"
	"go/ast"
	"go/parser"
	"go/token"
	"io/fs"
	"os"
	"os/exec"
	"path/filepath"
	"slices"
	"strings"
	"time"
)

const (
	longestRun = 10 * time.Second
	firstRuns  = 5
	moreRuns   = 40
)

type printed struct {
	out, complaint string
	status         int
	unfinished     bool
}

func runProgram(binary string) (printed, error) {
	dir, err := os.MkdirTemp("", "go2rust-gate-run")
	if err != nil {
		return printed{}, err
	}
	defer os.RemoveAll(dir)
	limit, cancel := context.WithTimeout(context.Background(), longestRun)
	defer cancel()
	cmd := exec.CommandContext(limit, binary)
	cmd.Dir = dir
	cmd.Args[0] = "program"
	cmd.WaitDelay = time.Second
	var out, complaints bytes.Buffer
	cmd.Stdout, cmd.Stderr = &out, &complaints
	err = cmd.Run()
	if limit.Err() != nil {
		return printed{unfinished: true}, nil
	}
	var exit *exec.ExitError
	if err != nil && !errors.As(err, &exit) {
		return printed{}, err
	}
	complaint, _, _ := bytes.Cut(complaints.Bytes(), []byte("\ngoroutine "))
	return printed{out: out.String(), complaint: string(complaint), status: cmd.ProcessState.ExitCode()}, nil
}

type golang struct {
	program   string
	printed   printed
	unordered bool
	varies    bool
	finishes  bool
}

func (g *gate) buildGo(p program) (golang, error) {
	built := golang{program: filepath.Join(g.work, "go", p.name, executable("program"))}
	if _, err := run(command{dir: p.module, env: []string{"CGO_ENABLED=0"}, name: "go", args: []string{"build", "-o", built.program, p.argument()}}); err != nil {
		return built, err
	}
	unordered, err := startsGoroutines(p.source())
	if err != nil {
		return built, err
	}
	built.unordered = unordered
	first, err := runProgram(built.program)
	if err != nil {
		return built, err
	}
	built.printed = first
	built.varies, built.finishes = first.unfinished, !first.unfinished
	return built, built.runAgain(firstRuns - 1)
}

func (b *golang) runAgain(runs int) error {
	for range runs {
		if !b.finishes {
			return nil
		}
		again, err := runProgram(b.program)
		if err != nil {
			return err
		}
		b.varies = b.varies || !b.same(again)
		b.finishes = !again.unfinished && again.status == b.printed.status
	}
	return nil
}

func startsGoroutines(dir string) (bool, error) {
	found := false
	err := filepath.WalkDir(dir, func(path string, entry fs.DirEntry, err error) error {
		if err != nil || entry.IsDir() || filepath.Ext(path) != ".go" {
			return err
		}
		file, err := parser.ParseFile(token.NewFileSet(), path, nil, parser.SkipObjectResolution)
		if err != nil {
			return err
		}
		ast.Inspect(file, func(n ast.Node) bool {
			switch n := n.(type) {
			case *ast.GoStmt:
				found = true
			case *ast.CallExpr:
				called, ok := n.Fun.(*ast.SelectorExpr)
				found = found || ok && (called.Sel.Name == "Go" || called.Sel.Name == "AfterFunc")
			}
			return !found
		})
		return nil
	})
	return found, err
}

func (b golang) same(got printed) bool {
	if b.unordered {
		return got.sorted() == b.printed.sorted()
	}
	return got == b.printed
}

func (b golang) accepts(got printed) bool {
	return b.same(got) || b.varies && (!b.finishes || !got.unfinished && got.status == b.printed.status)
}

func (p printed) sorted() printed {
	inOrder := func(text string) string {
		return strings.Join(slices.Sorted(strings.SplitSeq(text, "\n")), "\n")
	}
	p.out, p.complaint = inOrder(p.out), inOrder(p.complaint)
	return p
}

func (b *golang) wrong(program string) (string, error) {
	got, err := runProgram(program)
	if err != nil || b.accepts(got) {
		return "", err
	}
	if err := b.runAgain(moreRuns); err != nil || b.accepts(got) {
		return "", err
	}
	if b.varies && !got.unfinished {
		return fmt.Sprintf("Go always exits with %d, its Rust with %d: %s", b.printed.status, got.status, got.complaint), nil
	}
	if b.unordered {
		return b.printed.sorted().difference(got.sorted()), nil
	}
	return b.printed.difference(got), nil
}

func (want printed) difference(got printed) string {
	if got.unfinished {
		return fmt.Sprintf("it was still running after %s", longestRun)
	}
	for _, part := range []struct{ what, want, got string }{{"prints", want.out, got.out}, {"complains", want.complaint, got.complaint}} {
		if part.want == part.got {
			continue
		}
		old, new := slices.Collect(bytes.Lines([]byte(part.want))), slices.Collect(bytes.Lines([]byte(part.got)))
		for i := range max(len(old), len(new)) {
			var was, is []byte
			if i < len(old) {
				was = old[i]
			}
			if i < len(new) {
				is = new[i]
			}
			if !bytes.Equal(was, is) {
				return fmt.Sprintf("line %d: Go %s %q, its Rust %q", i+1, part.what, was, is)
			}
		}
	}
	return fmt.Sprintf("Go exits with %d, its Rust with %d", want.status, got.status)
}
