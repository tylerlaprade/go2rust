// Commands started from several goroutines at once, each with its stdout
// on a pipe the program copies from: syscall serializes the forks with
// its fork lock, which asks whether readers wait (hasWaitingReaders).
package main

import (
	"bytes"
	"fmt"
	"io"
	"os"
	"os/exec"
	"sync"
)

func run(i int) string {
	cmd := exec.Command("sh", "-c", fmt.Sprintf("echo out%d; echo err%d >&2", i, i))
	var out, errb bytes.Buffer
	r, w, err := os.Pipe()
	if err != nil {
		panic(err)
	}
	cmd.Stdout = w
	cmd.Stderr = &errb
	done := make(chan error, 1)
	go func() {
		_, err := io.Copy(&out, r)
		done <- err
	}()
	err = cmd.Start()
	w.Close()
	if err != nil {
		panic(err)
	}
	werr := cmd.Wait()
	cerr := <-done
	r.Close()
	return fmt.Sprint(out.String(), errb.String(), werr, cerr)
}

func main() {
	for round := 0; round < 10; round++ {
		var wg sync.WaitGroup
		res := make([]string, 4)
		for i := 0; i < 4; i++ {
			wg.Add(1)
			go func() {
				defer wg.Done()
				res[i] = run(i)
			}()
		}
		wg.Wait()
		if round == 0 {
			fmt.Printf("%q\n", res)
		}
	}
	fmt.Println("done")
}
