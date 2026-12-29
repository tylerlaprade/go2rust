package main

import (
	"fmt"
	"reflect"
	"time"
)

func ready(c <-chan time.Time) bool {
	select {
	case <-c:
		return true
	default:
		return false
	}
}

func main() {
	t := time.NewTimer(10 * time.Millisecond)
	stopped := time.NewTimer(10 * time.Millisecond)
	tick := time.NewTicker(10 * time.Millisecond)
	time.Sleep(150 * time.Millisecond)
	fmt.Println("timer", len(t.C), cap(t.C), reflect.ValueOf(t.C).Len(), reflect.ValueOf(t.C).Cap())
	fmt.Println("stop", stopped.Stop(), ready(stopped.C), stopped.Stop())
	fmt.Println("reset", t.Reset(time.Hour))
	tick.Reset(time.Hour)
	select {
	case <-t.C:
		fmt.Println("old timer")
	case <-tick.C:
		fmt.Println("old ticker")
	case <-time.After(50 * time.Millisecond):
		fmt.Println("still waiting")
	}
	tick.Stop()
	fmt.Println("immediate", t.Reset(0))
	<-t.C
	fmt.Println("received", t.Stop(), ready(time.After(0)))
	done := make(chan bool)
	f := time.AfterFunc(time.Hour, func() { done <- true })
	fmt.Println("callback", f.Stop(), f.Reset(0), <-done, f.Stop())
}
