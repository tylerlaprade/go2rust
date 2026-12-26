package main

import (
	"fmt"
	"os"
	"os/signal"
	"runtime"
	"syscall"
	"time"
)

type node struct{ left, right *node }

func grow(depth int) *node {
	if depth == 0 {
		return &node{}
	}
	return &node{grow(depth - 1), grow(depth - 1)}
}

func collectWhileOthersRun() int {
	done := make(chan int)
	for range 4 {
		go func() {
			n := 0
			for range 20 {
				if grow(12).left != nil {
					n++
				}
			}
			done <- n
		}()
	}
	for range 10 {
		runtime.GC()
	}
	return <-done + <-done + <-done + <-done
}

var keep = map[int]bool{4: true, 5: true, 6: true, 7: true, 8: true, 9: true, 10: runtime.GOOS == "darwin", 11: true, 12: runtime.GOOS == "darwin", 17: true, 18: true, 19: true, 20: true, 21: true, 22: true, 23: true, 32: true, 33: true, 34: true}

func main() {
	last := 31
	if runtime.GOOS == "linux" {
		last = 64
	}
	for _, how := range []string{"notify", "ignore", "reset", "notify again"} {
		c := make(chan os.Signal, 10000)
		switch how {
		case "ignore":
			signal.Ignore()
		case "reset":
			signal.Reset()
		default:
			signal.Notify(c)
		}
		fmt.Println(how, collectWhileOthersRun())
		for s := 1; s <= last; s++ {
			if keep[s] || how == "reset" {
				continue
			}
			syscall.Kill(syscall.Getpid(), syscall.Signal(s))
			if how == "ignore" {
				fmt.Print(s, signal.Ignored(syscall.Signal(s)), " ")
				continue
			}
			for {
				select {
				case got := <-c:
					if got != syscall.Signal(s) {
						continue
					}
					fmt.Print(s, " ")
				case <-time.After(time.Second):
					fmt.Print(s, " missing ")
				}
				break
			}
		}
		fmt.Println(collectWhileOthersRun())
		signal.Stop(c)
	}
	if runtime.GOOS == "linux" {
		signal.Ignore()
		syscall.Kill(syscall.Getpid(), 34)
		time.Sleep(time.Second)
		fmt.Println("34 did nothing")
	}
}
