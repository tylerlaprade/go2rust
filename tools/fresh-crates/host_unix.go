//go:build unix

package main

import (
	"os/exec"
	"syscall"
)

func peakMemory(cmd *exec.Cmd) (int64, error) {
	if err := cmd.Run(); err != nil {
		return 0, err
	}
	return cmd.ProcessState.SysUsage().(*syscall.Rusage).Maxrss, nil
}
