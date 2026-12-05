package main

import (
	"fmt"
	"sort"
	"strings"
	"sync"
)

// fmt.Fprintf to a writer of the program's own whose Write takes a
// sync.Mutex, from several goroutines: the formatted write held the lock
// on the writer variable's cell while Write waited on the mutex, which the
// runtime stops as a wait that can last forever.

type lockedWriter struct {
	mu    sync.Mutex
	lines []string
}

func (w *lockedWriter) Write(p []byte) (int, error) {
	w.mu.Lock()
	defer w.mu.Unlock()
	w.lines = append(w.lines, strings.TrimSuffix(string(p), "\n"))
	return len(p), nil
}

func main() {
	lw := &lockedWriter{}
	var wg sync.WaitGroup
	for i := 0; i < 4; i++ {
		wg.Add(1)
		go func() {
			defer wg.Done()
			for j := 0; j < 3; j++ {
				fmt.Fprintf(lw, "worker %d step %d\n", i, j)
			}
		}()
	}
	wg.Wait()
	n, err := fmt.Fprintln(lw, "done")
	sort.Strings(lw.lines)
	fmt.Println(len(lw.lines), n, err)
	fmt.Println(strings.Join(lw.lines[:3], " | "))
}
