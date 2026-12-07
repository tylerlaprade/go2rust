// A goroutine that formats pointers to a type with value methods, received
// as interface values: %T names the pointer and %+v prints its fields.
package main

import "fmt"

type Shape interface{ Area() int }

type Rect struct{ W, H int }

func (r Rect) Area() int { return r.W * r.H }

func main() {
	shapes := make(chan Shape)
	done := make(chan []string)
	go func() {
		var lines []string
		for s := range shapes {
			lines = append(lines, fmt.Sprintf("%-10T|%v|%+v|%3d", s, s, s, s.Area()))
			var boxed any = s
			if p, ok := boxed.(*Rect); ok {
				lines = append(lines, fmt.Sprint("pointer ", p.W))
			}
		}
		done <- lines
	}()
	shapes <- &Rect{1, 2}
	shapes <- Rect{3, 4}
	close(shapes)
	for _, line := range <-done {
		fmt.Println(line)
	}
}
