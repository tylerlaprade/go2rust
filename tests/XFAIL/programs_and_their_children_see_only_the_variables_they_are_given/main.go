package main

import (
	"fmt"
	"os"
	"os/exec"
	"runtime"
	"slices"
	"strings"
)

const key = "GC_RETRY_SIGNALS"

func environment(given []string) []string {
	self, err := os.Executable()
	if err != nil {
		panic(err)
	}
	child := exec.Command(self, "child")
	child.Env = given
	out, err := child.Output()
	if err != nil {
		panic(err)
	}
	return strings.Split(strings.TrimSuffix(string(out), "\x00"), "\x00")
}

func main() {
	if len(os.Args) > 1 {
		for _, v := range os.Environ() {
			fmt.Print(v, "\x00")
		}
		return
	}
	value, set := os.LookupEnv(key)
	fmt.Printf("%q %v\n", value, set)
	mine := os.Environ()
	fmt.Println("inherited", slices.Equal(environment(nil), mine))
	for _, v := range []string{"", "0", "1"} {
		given := append(slices.Clone(mine), key+"="+v)
		seen := environment(given)
		if runtime.GOOS == "windows" {
			slices.Sort(seen)
			slices.Sort(given)
		}
		fmt.Printf("%q %v\n", v, slices.Equal(seen, given))
	}
}
