package main

import (
	"fmt"
	"time"
)

// fmt calls no String method on a value it reaches through an unexported
// field, whichever package declares the value's type: time.Duration,
// time.Month and time.Weekday print their numbers there.
type Server struct {
	addr     string
	timeout  time.Duration
	Timeout  time.Duration
	month    time.Month
	Month    time.Month
	day      time.Weekday
	backoffs []time.Duration
	Backoffs []time.Duration
	retries  int
}

func main() {
	s := Server{
		addr:     ":80",
		timeout:  5 * time.Second,
		Timeout:  1500 * time.Millisecond,
		month:    time.March,
		Month:    time.March,
		day:      time.Friday,
		backoffs: []time.Duration{time.Millisecond, 2 * time.Minute},
		Backoffs: []time.Duration{time.Hour},
		retries:  3,
	}
	fmt.Printf("%v\n%+v\n", s, s)
	fmt.Println(s)
	fmt.Println(s.timeout, s.month, s.day, s.backoffs)
	p := &s
	fmt.Printf("%+v\n", *p)
	fmt.Println(fmt.Sprint(Server{}))
}
