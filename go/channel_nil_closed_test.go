package main

import (
	"strings"
	"testing"
)

func TestGoChannelPanicsOnClosedSendAndBadClose(t *testing.T) {
	rust := transpileTypedConcurrentRegression(t, `package main

func main() {
	ch := make(chan int, 1)
	close(ch)
	ch <- 1
}
`)
	for _, want := range []string{
		`None => panic!("send on closed channel")`,
		`panic!("close of nil channel")`,
		`panic!("close of closed channel")`,
		"Self::block_forever();",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("the channel helper should have %q:\n%s", want, rust)
		}
	}
}

func TestCommaOkReceiveIntoVariableNamedV(t *testing.T) {
	rust := transpileTypedConcurrentRegression(t, `package main

import "fmt"

func main() {
	ch := make(chan int, 1)
	ch <- 5
	var v int
	var ok bool
	v, ok = <-ch
	fmt.Println(v, ok)
}
`)
	if !strings.Contains(rust, ".recv() { Some(__received) => {") || strings.Contains(rust, ".recv() { Some(v) => {") {
		t.Fatalf("the received value should not shadow the target v:\n%s", rust)
	}
}
