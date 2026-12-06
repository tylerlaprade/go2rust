// In a program with goroutines: log translated from source, a Logger
// shared by goroutines, whose lines are whole however the writes
// interleave, and Fatalf, which exits with status 1.
package main

import (
	"bytes"
	"fmt"
	"log"
	"os"
	"sort"
	"strings"
	"sync"
)

func main() {
	var buf bytes.Buffer
	shared := log.New(&buf, "w: ", log.Lmsgprefix)
	var wg sync.WaitGroup
	for i := 0; i < 4; i++ {
		wg.Add(1)
		go func() {
			defer wg.Done()
			for j := 0; j < 3; j++ {
				shared.Printf("worker %d step %d %v", i, j, fmt.Errorf("e%d", j))
			}
		}()
	}
	wg.Wait()
	lines := strings.Split(strings.TrimSuffix(buf.String(), "\n"), "\n")
	sort.Strings(lines)
	fmt.Println(len(lines))
	for _, line := range lines {
		fmt.Println(line)
	}

	log.SetFlags(0)
	log.SetOutput(os.Stdout)
	done := make(chan bool)
	go func() {
		log.Println("from a goroutine")
		done <- true
	}()
	<-done
	log.Fatalf("stopping after %d lines", len(lines))
}
