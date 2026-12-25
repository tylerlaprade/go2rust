package main

import (
	"fmt"
	"os"
	"os/exec"
	"runtime"
	"strings"
	"sync"
)

const runs = 400

func finishAndBlock() {
	c := make(chan int)
	for i := range 8 {
		go func() {
			if i%2 == 0 {
				c <- i
			}
		}()
	}
}

func ending(self, main string) string {
	out, err := exec.Command(self, main).CombinedOutput()
	var fatal []string
	for line := range strings.Lines(string(out)) {
		if strings.HasPrefix(line, "fatal error: ") {
			fatal = append(fatal, line)
		}
	}
	if len(fatal) != 1 || err == nil || err.Error() != "exit status 2" {
		return fmt.Sprintf("%q %v, whole output:\n%s", fatal, err, out)
	}
	return fmt.Sprintf("%q %v", fatal, err)
}

func main() {
	if len(os.Args) > 1 {
		finishAndBlock()
		if os.Args[1] == "waits" {
			<-make(chan int)
		}
		runtime.Goexit()
	}
	self, err := os.Executable()
	if err != nil {
		panic(err)
	}
	for _, main := range []string{"exits", "waits"} {
		var mu sync.Mutex
		seen := map[string]int{}
		var workers sync.WaitGroup
		for range 4 {
			workers.Go(func() {
				for range runs / 4 {
					end := ending(self, main)
					mu.Lock()
					seen[end]++
					mu.Unlock()
				}
			})
		}
		workers.Wait()
		fmt.Println("main", main)
		for end, n := range seen {
			fmt.Println(n, end)
		}
	}
}
