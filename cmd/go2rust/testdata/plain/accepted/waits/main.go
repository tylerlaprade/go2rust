package main

import (
	"fmt"
	"time"
)

const (
	wait  = 3 * time.Millisecond
	short = wait / 3
	limit = 40 * time.Millisecond
)

type task struct {
	name  string
	delay time.Duration
}

func total(a, b time.Duration) time.Duration { return a + b }

func pick(slow bool) time.Duration {
	if slow {
		return limit
	}
	return 1500 * time.Microsecond
}

func main() {
	time.Sleep(wait)
	time.Sleep(wait * 2)
	time.Sleep(2*wait + time.Microsecond)
	time.Sleep(wait / 2)
	time.Sleep(0)
	time.Sleep(-time.Second)
	var none time.Duration
	first := task{"first", short}
	second := task{name: "second"}
	both := total(first.delay, second.delay)
	fmt.Println(none == second.delay, both == short, both < wait, none > 0, pick(true) >= limit, pick(false) == 1500000)
	next := both + pick(false)
	time.Sleep(next)
	fmt.Println(second.name, next == 2500*time.Microsecond, wait*2 == 6*time.Millisecond, first == second)
}
