package main

import (
	"fmt"
	"os"
	"os/exec"
)

func main() {
	if len(os.Args) > 1 {
		fmt.Println("child", len(os.Args))
		fmt.Fprintln(os.Stderr, "diagnostic")
		if len(os.Args) == 2 {
			os.Exit(7)
		}
		return
	}
	args := []string{"one two", "three"}
	cmd := exec.Command(os.Args[0], args...)
	cmd.Stdin = os.Stdin
	cmd.Stdout = os.Stdout
	cmd.Stderr = os.Stderr
	if err := cmd.Run(); err != nil {
		fmt.Println("unexpected failure")
	}
	if err := exec.Command(os.Args[0], "silent").Run(); err != nil {
		fmt.Println("child failed")
	}
	if err := exec.Command("./missing-child-binary").Run(); err != nil {
		fmt.Println("missing")
	}
}
