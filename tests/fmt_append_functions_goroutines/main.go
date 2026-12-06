// In a program with goroutines: fmt.Append, Appendf and Appendln append what Sprint, Sprintf and Sprintln
// format: onto nil, onto a slice with room to spare, and onto a defined
// byte slice type, with a format and arguments only known at run time.
package main

import (
	"fmt"
	"sync"
)

type Line []byte

func render(format string, args ...any) []byte {
	return fmt.Appendf(nil, format, args...)
}

func main() {
	var b []byte
	fmt.Println(b == nil, fmt.Append(b) == nil)
	b = fmt.Append(b, "x=", 1, " ", true)
	b = fmt.Appendf(b, " %05.1f|%-4s|%v", 3.14159, "ab", []int{1, 2})
	b = fmt.Appendln(b, " tail", 'c')
	fmt.Printf("%q\n", b)

	room := make([]byte, 0, 32)
	room = append(room, "pre:"...)
	grown := fmt.Appendf(room, "%d", 42)
	fmt.Println(string(room), string(grown), len(room), len(grown), cap(grown))

	var l Line = Line("> ")
	l = fmt.Appendln(l, "line", 2)
	fmt.Print(string(l))

	args := []any{"a", 3}
	fmt.Println(string(render("%s-%d", args...)), string(render("plain")))
	fmt.Println(string(fmt.Append(nil, 1, 2, "s", 3)))

	lines := make([][]byte, 3)
	var wg sync.WaitGroup
	for i := range lines {
		wg.Add(1)
		go func() {
			defer wg.Done()
			lines[i] = fmt.Appendf(lines[i], "worker %d", i)
			lines[i] = fmt.Appendln(lines[i], ":", i*i)
		}()
	}
	wg.Wait()
	for _, line := range lines {
		fmt.Print(string(line))
	}
}
