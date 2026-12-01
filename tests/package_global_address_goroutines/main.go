package main

import "fmt"

// A pointer to a package-level variable reaches the variable: writes
// through it are seen by the variable, and writes to the variable by the
// pointer (#421).

type Counter struct{ n int }

func (c *Counter) Inc() { c.n++ }

var count int
var label = "start"
var total Counter
var limits [2]int
var current *int = &count

type holder struct{ p *int }

func set(p *int, v int) { *p = v }

func rename(s *string) { *s += "!" }

func swap(a, b *int) { *a, *b = *b, *a }

var other = 7

func main() {
	done := make(chan bool)
	go func() {
		*current = 1
		done <- true
	}()
	<-done
	fmt.Println(count)

	p := &count
	*p = 5
	fmt.Println(count, *p)
	count = 6
	fmt.Println(*p)

	set(&count, 8)
	rename(&label)
	fmt.Println(count, label)

	t := &total
	t.n = 2
	t.Inc()
	total.Inc()
	fmt.Println(total, *t)

	l := &limits
	l[1] = 9
	fmt.Println(limits)

	h := holder{p: &other}
	*h.p = 11
	fmt.Println(other)

	swap(&count, &other)
	fmt.Println(count, other)

	*current = 20
	fmt.Println(count)
	current = &other
	*current = 30
	fmt.Println(count, other)

	pp := &p
	**pp = 40
	fmt.Println(count)

	copied := count
	copied++
	fmt.Println(copied, count)
}
