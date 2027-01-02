// A stopped timer will not fire, so a goroutine left waiting on its
// channel waits forever, and Go reports the deadlock at once. Each
// stopped timer, ticker and AfterFunc counted as a sleeper until the
// time it would have fired, an hour later.
package main

import (
	"fmt"
	"time"
)

func main() {
	t := time.NewTimer(time.Hour)
	fmt.Println("stopped:", t.Stop())
	time.AfterFunc(time.Hour, func() {}).Stop()
	time.NewTicker(time.Hour).Stop()

	t.Reset(10 * time.Millisecond)
	<-t.C
	fmt.Println("fired after reset")

	fmt.Println("waiting")
	<-t.C
}
