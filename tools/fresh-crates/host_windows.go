package main

import (
	"os/exec"
	"syscall"
	"unsafe"
)

func peakMemory(cmd *exec.Cmd) (int64, error) {
	if err := cmd.Start(); err != nil {
		return 0, err
	}
	var counters struct {
		Size, PageFaultCount                               uint32
		PeakWorkingSetSize                                 uintptr
		WorkingSetSize                                     uintptr
		QuotaPeakPagedPoolUsage, QuotaPagedPoolUsage       uintptr
		QuotaPeakNonPagedPoolUsage, QuotaNonPagedPoolUsage uintptr
		PagefileUsage, PeakPagefileUsage                   uintptr
	}
	counters.Size = uint32(unsafe.Sizeof(counters))
	var result error
	err := cmd.Process.WithHandle(func(handle uintptr) {
		if result = cmd.Wait(); result != nil {
			return
		}
		info := syscall.NewLazyDLL("kernel32.dll").NewProc("K32GetProcessMemoryInfo")
		ok, _, err := info.Call(handle, uintptr(unsafe.Pointer(&counters)), uintptr(counters.Size))
		if ok == 0 {
			result = err
		}
	})
	if err != nil {
		cmd.Wait()
		return 0, err
	}
	return int64(counters.PeakWorkingSetSize), result
}
