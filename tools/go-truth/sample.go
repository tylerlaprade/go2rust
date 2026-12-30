package main

import (
	"context"
	"fmt"
	"io"
	"os"
	"os/exec"
	"path/filepath"
	"runtime"
	"strconv"
	"strings"
	"time"
)

const samplingLimit = 30 * time.Second

func sampleThenKill(program *os.Process, place string, log io.Writer) error {
	if runtime.GOOS != "darwin" {
		return program.Kill()
	}
	ctx, cancel := context.WithTimeout(context.Background(), samplingLimit)
	defer cancel()
	memory, err := exec.CommandContext(ctx, "vm_stat").CombinedOutput()
	fmt.Fprintf(log, "memory while the program was still running (%v)\n%s", err, memory)
	family := withDescendants(ctx, program.Pid)
	for _, pid := range family {
		report := filepath.Join(place, fmt.Sprintf("sample-%d.txt", pid))
		said, err := exec.CommandContext(ctx, "sample", strconv.Itoa(pid), "1", "-mayDie", "-file", report).CombinedOutput()
		stacks, readErr := os.ReadFile(report)
		if readErr != nil {
			fmt.Fprintf(log, "no sample of process %d (%v)\n%s", pid, err, said)
			continue
		}
		calls, _, _ := strings.Cut(string(stacks), "\nBinary Images:")
		fmt.Fprintf(log, "sample of process %d\n%s\n", pid, calls)
	}
	for _, pid := range family[1:] {
		if child, err := os.FindProcess(pid); err == nil {
			child.Kill()
		}
	}
	return program.Kill()
}

func withDescendants(ctx context.Context, pid int) []int {
	family := []int{pid}
	children, _ := exec.CommandContext(ctx, "pgrep", "-P", strconv.Itoa(pid)).Output()
	for _, child := range strings.Fields(string(children)) {
		if id, err := strconv.Atoi(child); err == nil {
			family = append(family, withDescendants(ctx, id)...)
		}
	}
	return family
}
