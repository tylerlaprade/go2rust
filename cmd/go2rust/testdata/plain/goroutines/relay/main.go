package main

import (
	"bufio"
	"fmt"
	"os"
	"sync"
	"time"
)

const (
	notes = "notes.txt"
	ready = "ready"
)

func main() {
	var wg sync.WaitGroup
	wg.Add(2)
	go show(&wg)
	go save(&wg)
	wg.Wait()
	fmt.Println("both ended")
}

func save(wg *sync.WaitGroup) {
	defer wg.Done()
	note()
	if err := os.MkdirAll(ready, 0o755); err != nil {
		fmt.Fprintln(os.Stderr, "no folder:", err)
	}
}

func note() {
	f, err := os.Create(notes)
	if err != nil {
		fmt.Fprintln(os.Stderr, "no notes:", err)
		return
	}
	defer f.Close()
	w := bufio.NewWriter(f)
	defer w.Flush()
	scanner := bufio.NewScanner(os.Stdin)
	for scanner.Scan() {
		w.WriteString("noted " + scanner.Text() + "\n")
	}
}

func show(wg *sync.WaitGroup) {
	defer wg.Done()
	for {
		if _, err := os.Lstat(ready); err != nil {
			time.Sleep(5 * time.Millisecond)
			continue
		}
		break
	}
	f, err := os.Open(notes)
	if err != nil {
		fmt.Fprintln(os.Stderr, "no notes:", err)
		return
	}
	defer f.Close()
	scanner := bufio.NewScanner(f)
	for scanner.Scan() {
		fmt.Println(scanner.Text())
	}
}
