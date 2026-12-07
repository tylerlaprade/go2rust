// Goroutines that toggle permission flags with the complement of a defined
// integer type, ^mask, and print the results with the type's String.
package main

import (
	"fmt"
	"sort"
	"sync"
)

type Perm uint8

const (
	Read Perm = 1 << iota
	Write
	Exec
)

func (p Perm) String() string {
	return fmt.Sprintf("%c%c%c", "-r"[p&Read], "-w"[(p&Write)>>1], "-x"[(p&Exec)>>2])
}

func main() {
	files := map[string]Perm{"a": Read | Write, "b": Read | Exec, "c": Write}
	var mu sync.Mutex
	var wg sync.WaitGroup
	var lines []string
	for name, p := range files {
		wg.Add(1)
		go func() {
			defer wg.Done()
			mu.Lock()
			defer mu.Unlock()
			lines = append(lines, fmt.Sprint(name, " ", p, " ", ^p&(Read|Write|Exec), " ", p&^Write))
		}()
	}
	wg.Wait()
	sort.Strings(lines)
	for _, l := range lines {
		fmt.Println(l)
	}
	ch := make(chan Perm, 1)
	go func() { ch <- ^Write & 7 }()
	fmt.Println(<-ch)
}
