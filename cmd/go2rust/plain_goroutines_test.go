package main

import (
	"bytes"
	"context"
	"os/exec"
	"strings"
	"testing"
	"time"
)

func TestPlainProgramRunsGoroutines(t *testing.T) {
	for _, test := range []struct {
		name, input, want string
		crashes           bool
	}{
		{"relay", "one\ntwo\n", "noted one\nnoted two\nboth ended\n", false},
		{"relay", "", "both ended\n", false},
		{"crash", "", "31\n28\n31\n", true},
		{"text", "", "item,item,item, line1;line1;line1;\nfile15\nfile15.txt!\n", false},
		{"sums", "", "250000 249500 499500\n", false},
	} {
		t.Run(test.name+" given "+test.input, func(t *testing.T) {
			inGo, inRust := bothPrograms(t, "goroutines", test.name)
			for _, program := range []string{inGo, inRust} {
				ctx, stop := context.WithTimeout(t.Context(), 30*time.Second)
				defer stop()
				run := exec.CommandContext(ctx, program)
				run.Dir = t.TempDir()
				run.Stdin = strings.NewReader(test.input)
				var printed, complaints bytes.Buffer
				run.Stdout, run.Stderr = &printed, &complaints
				err := run.Run()
				if ctx.Err() != nil {
					t.Fatalf("%s didn't end", program)
				}
				if printed.String() != test.want || (err != nil) != test.crashes {
					t.Errorf("%s printed\n%s\nand ended with %v:\n%s", program, printed.String(), err, complaints.String())
				}
			}
		})
	}
}
