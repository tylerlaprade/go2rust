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
		{"rows", "", "0 6 21 7 15\n0 0 1496\n", false},
		{"worker_panic", "", "before\n", true},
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

var parallelHolders = []holder{
	{name: "passed index", program: parallelRowsProgram("func(i int)", "i"), value: "i"},
	{name: "captured index", program: parallelRowsProgram("func()", ""), value: "i"},
}

func parallelRowsProgram(function, argument string) string {
	return "func doubled(n int) int { return n*2 }\n\nfunc fill(input []int) []int {\n n:=len(input)\n out:=make([]int,n)\n var wg sync.WaitGroup\n wg.Add(n)\n for i:=range input {\n go " + function + " {\n defer wg.Done()\n BODY\n }(" + argument + ")\n }\n wg.Wait()\n return out\n}\n\nfunc main() {\n out:=fill([]int{1,3,5})\n fmt.Println(out[0],out[1],out[2])\n}"
}

var parallelUses = []heldUse{
	{"read a neighbor", `out[VALUE] = input[(VALUE+1)%n]`},
	{"call a function", `out[VALUE] = doubled(input[VALUE])`},
	{"use a local", `x:=input[VALUE]; x++; out[VALUE]=x`},
	{"write another element", `out[0]=input[VALUE]`},
	{"read another output", `out[VALUE]=out[0]`},
	{"write the input", `input[VALUE]++; out[VALUE]=input[VALUE]`},
	{"print", `fmt.Println(VALUE); out[VALUE]=1`},
}
