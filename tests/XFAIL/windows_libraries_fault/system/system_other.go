//go:build !windows

package system

import (
	"fmt"
	"os"
)

const Nowhere = "a call to nowhere"

func ReadsWritesOrRuns(string) {
	os.Exit(2)
}

func AsOnWindows(_ string, err error, name, where string) string {
	access := map[string]int{"RtlFillMemory": 1, Nowhere: 8}[name]
	stack := "main.crash()\nmain.main()\n"
	if where != "main" {
		stack = "main.crash()\nmain.main.func1()\ncreated by main.main in goroutine 1\n"
	}
	return fmt.Sprintf("%v .\nException 0xc0000005 %#x 0x10 .\n%s", err, access, stack)
}
