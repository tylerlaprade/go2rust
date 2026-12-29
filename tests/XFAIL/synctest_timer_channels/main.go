package main

import (
	"fmt"
	"testing"
	"testing/synctest"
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
	synctest.Test(new(testing.T), func(*testing.T) {
		t := time.NewTimer(0)
		fmt.Println("unread", len(t.C), cap(t.C))
		fmt.Println("stop", t.Stop(), ready(t.C))
		fmt.Println("start", t.Reset(0))
		fmt.Println("reset", t.Reset(time.Hour), ready(t.C))
		t.Stop()
		tick := time.NewTicker(time.Second)
		synctest.Sleep(2 * time.Second)
		fmt.Println("ticker", len(tick.C), cap(tick.C))
		tick.Reset(3 * time.Second)
		fmt.Println("old tick", ready(tick.C))
		start := time.Now()
		fmt.Println("new tick", (<-tick.C).Sub(start))
		synctest.Sleep(4 * time.Second)
		tick.Stop()
		fmt.Println("stopped tick", ready(tick.C))
		c := time.After(time.Second)
		fmt.Println("after", cap(c), ready(c))
		synctest.Sleep(time.Second)
		fmt.Println("due", len(c), ready(c))
		f := time.AfterFunc(time.Second, func() { fmt.Println("called") })
		synctest.Sleep(2 * time.Second)
		fmt.Println("after func", f.Stop(), f.Reset(time.Hour), f.Stop())
		ordinary := make(chan int, 1)
		ordinary <- 1
		fmt.Println("ordinary", len(ordinary), cap(ordinary), <-ordinary)
	})
}
