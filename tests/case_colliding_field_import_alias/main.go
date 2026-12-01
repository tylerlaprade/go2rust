package main

import (
	"fmt"
	runner "os/exec"
)

// A field runner beside Runner takes the suffix, but the import runner is
// still the module runner, which the selector names (#387).
type pair struct{ runner, Runner int }

func main() {
	p := pair{1, 2}
	p.runner++
	_, err := runner.LookPath("__go2rust_missing_executable__")
	fmt.Println(p.runner, p.Runner, err != nil)
}
