package main

import (
	"strings"
	"testing"
)

func TestParallelAssignmentToChannelFieldIsBare(t *testing.T) {
	rust := transpileTypedConcurrentRegression(t, `package main

import "fmt"

type holder struct {
	ch chan int
}

func main() {
	h := &holder{}
	var n int
	h.ch, n = make(chan int, 1), 3
	h.ch <- n
	fmt.Println(<-h.ch)
}
`)
	if !strings.Contains(rust, "let __tmp_0 = GoChannel::<i64>::new_buffered(1 as usize);") || strings.Contains(rust, ".ch.lock()") || !strings.Contains(rust, ".ch = __tmp_0;") {
		t.Fatalf("the channel field should take the bare channel:\n%s", rust)
	}
}
