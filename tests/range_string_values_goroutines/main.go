// A range over a string read from a field, an element, a map entry, a
// concatenation, an assertion or a pointee ranges over that string, as one
// over a variable or a call does. Here a goroutine ranges over a field too.
package main

import (
	"fmt"
)

type Job struct {
	ID   int
	Data string
}

func (j Job) Text() string { return j.Data + "!" }

// A receiver's field is ranged over too, through a value or a pointer.
func (j Job) Count() int {
	n := 0
	for range j.Data {
		n++
	}
	return n
}

func (j *Job) Vowels() int {
	n := 0
	for _, r := range j.Data {
		if r == 'a' {
			n++
		}
	}
	return n
}

func name() string { return "xyz" }

func count(s string) int { return len(s) }

func main() {
	j := Job{1, "abc"}
	pj := &j
	words := []string{"hi", "yo"}
	m := map[string]string{"k": "val"}
	bs := []byte("by")
	n := 0
	for range j.Data {
		n++
	}
	for _, r := range pj.Data {
		n += int(r % 2)
	}
	for i := range name() {
		n += i
	}
	for i, r := range words[1] {
		n += i + int(r%3)
	}
	for _, r := range m["k"] {
		n += int(r % 5)
	}
	for _, r := range j.Text() {
		n += int(r % 7)
	}
	for _, r := range "AB" {
		n += int(r % 11)
	}
	for _, r := range "a" + j.Data {
		n += int(r % 13)
	}
	for _, r := range string(bs) {
		n += int(r % 17)
	}
	ps := &j.Data
	var v any = "any"
	for _, r := range *ps {
		n += int(r % 19)
	}
	for _, r := range v.(string) {
		n += int(r % 23)
	}
	for _, r := range j.Data[1:] {
		n += int(r % 29)
	}
	fmt.Println(n, count(j.Data))
	fmt.Println(j.Count(), pj.Vowels())

	done := make(chan int)
	go func(job Job) {
		vowels := 0
		for _, r := range job.Data {
			if r == 'a' {
				vowels++
			}
		}
		done <- vowels
	}(j)
	fmt.Println(<-done)
}
