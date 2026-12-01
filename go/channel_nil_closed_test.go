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

// A send blocked on a full buffer waits in line, and a receive that frees a
// slot puts the oldest waiting value in it under the channel's lock: the
// send completes then, so a close right after the receive doesn't make it
// panic (#532, buffered_channel_blocked_send_admitted).
func TestGoChannelReceiveAdmitsABlockedBufferedSend(t *testing.T) {
	rust := transpileTypedConcurrentRegression(t, `package main

func main() {
	ch := make(chan int, 1)
	ch <- 1
	go func() { ch <- 2 }()
	<-ch
	close(ch)
}
`)
	for _, want := range []string{
		"pending: std::collections::VecDeque<(u64, T)>,",
		"state.pending.push_back((ticket, val));",
		"if let Some((ticket, pending)) = state.pending.pop_front() {\n            state.queue.push_back((ticket, true, pending));",
		"while let Some((ticket, _)) = state.pending.pop_front() {\n            state.cancelled.insert(ticket);",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
}
