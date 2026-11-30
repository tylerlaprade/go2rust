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
		`panic!("send on closed channel")`,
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

// TestGoChannelSharesOneStateForCloseAndSelect checks that a close and a
// blocked send share the channel's state, so the send panics, and that a
// select's probe reads the state without the lock a blocked receive holds
// (#495, items 4 and 5).
func TestGoChannelSharesOneStateForCloseAndSelect(t *testing.T) {
	rust := transpileTypedConcurrentRegression(t, `package main

func main() {
	ch := make(chan int)
	go func() { <-ch }()
	select {
	case ch <- 1:
	default:
	}
}
`)
	for _, want := range []string{
		"state: std::sync::Mutex<GoChannelState<T>>,",
		"changed: std::sync::Condvar,",
		"if state.cancelled.remove(&ticket) {",
		"if let Some(receiver) = state.waiters.pop_front() {\n            state.handoffs.insert(receiver, val);",
		"if let Some(value) = state.handoffs.remove(&ticket) {",
		"if completed {\n                kept.push_back((ticket, completed, value));",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("the channel helper should have %q:\n%s", want, rust)
		}
	}
	if strings.Contains(rust, "std::sync::mpsc::sync_channel") {
		t.Fatalf("the channel helper should not hold its values in an mpsc channel:\n%s", rust)
	}
}
