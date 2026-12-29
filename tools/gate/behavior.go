package main

import (
	"bytes"
	"context"
	"errors"
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"slices"
	"strings"
	"sync"
	"sync/atomic"
	"time"
)

const (
	longestRun = 10 * time.Second
	firstRuns  = 5
	moreRuns   = 40
	crowdRuns  = 1000
	crowdSize  = 32
	crowdLasts = time.Minute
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
	program  string
	printed  printed
	varies   bool
	finishes bool
}

func (g *gate) buildGo(p program) (golang, error) {
	built := golang{program: filepath.Join(g.work, "go", p.name, executable("program"))}
	if _, err := run(command{dir: p.module, env: []string{"CGO_ENABLED=0"}, name: "go", args: []string{"build", "-o", built.program, p.argument()}}); err != nil {
		return built, err
	}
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
		b.varies = b.varies || again != b.printed
		b.finishes = !again.unfinished && again.status == b.printed.status
	}
	return nil
}

func (b golang) accepts(got printed) bool {
	return got == b.printed || b.varies && (!b.finishes || !got.unfinished && got.status == b.printed.status)
}

func (p printed) sorted() printed {
	inOrder := func(text string) string {
		return strings.Join(slices.Sorted(strings.Lines(text)), "")
	}
	p.out, p.complaint = inOrder(p.out), inOrder(p.complaint)
	return p
}

func (b golang) reorders(want printed) (bool, error) {
	over := time.Now().Add(crowdLasts)
	var found atomic.Bool
	var runs atomic.Int64
	var crowd sync.WaitGroup
	failed := make([]error, crowdSize)
	for i := range failed {
		crowd.Go(func() {
			for failed[i] == nil && !found.Load() && runs.Add(1) <= crowdRuns && time.Now().Before(over) {
				got, err := runProgram(b.program)
				if err == nil && got != b.printed && got.sorted() == want.sorted() {
					found.Store(true)
				}
				if !errors.Is(err, exec.ErrWaitDelay) {
					failed[i] = err
				}
			}
		})
	}
	crowd.Wait()
	return found.Load(), errors.Join(failed...)
}

func (b *golang) wrong(program string) (string, error) {
	got, err := runProgram(program)
	if err != nil || b.accepts(got) {
		return "", err
	}
	if err := b.runAgain(moreRuns); err != nil || b.accepts(got) {
		return "", err
	}
	if !got.unfinished {
		if reorders, err := b.reorders(got); err != nil || reorders {
			return "", err
		}
	}
	if b.varies && !got.unfinished {
		return fmt.Sprintf("Go always exits with %d, its Rust with %d: %s", b.printed.status, got.status, got.complaint), nil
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
