//go:build unix

package slow

import (
	"fmt"
	"runtime"
	"sync"
	"sync/atomic"
	"syscall"
)

func LinesFrom(printers int) int {
	pipe := make([]int, 2)
	check(syscall.Pipe(pipe))
	stdout, err := syscall.Dup(1)
	check(err)
	putAtStdout(pipe[1])

	runtime.GOMAXPROCS(2)
	line := fmt.Sprintf("%4000d", 1)
	var started atomic.Int64
	var printed sync.WaitGroup
	for i := range printers {
		printed.Go(func() {
			started.Add(1)
			fmt.Println(i, line)
		})
	}
	for started.Load() < int64(printers) {
		runtime.Gosched()
	}

	lines := 0
	text := make([]byte, 1<<16)
	for lines < printers {
		n, err := syscall.Read(pipe[0], text)
		check(err)
		for _, b := range text[:n] {
			if b == '\n' {
				lines++
			}
		}
	}
	printed.Wait()
	putAtStdout(stdout)
	return lines
}

func putAtStdout(fd int) {
	check(syscall.Close(1))
	if got, err := syscall.Dup(fd); err != nil || got != 1 {
		panic("stdout was not replaced")
	}
}

func check(err error) {
	if err != nil {
		panic(err)
	}
}
