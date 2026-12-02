package main

import (
	"strings"
	"testing"
)

func TestTupleDeclaredChannelsAreBare(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

func mark(start, done chan bool) {
	<-start
	done <- true
}

func main() {
	start, done := make(chan bool), make(chan bool)
	go mark(start, done)
	start <- true
	<-done
}
`)
	if !strings.Contains(rust, "let start_thread = start.clone();") || strings.Contains(rust, "start.lock()") {
		t.Fatalf("the go statement should copy the bare channel's handle:\n%s", rust)
	}
}

func TestTupleDeclaredChannelFromVariableCopiesItsHandle(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func main() {
	other := make(chan string, 1)
	alias, n := other, 1
	go func() { alias <- "x" }()
	fmt.Println(<-other, n)
}
`)
	if !strings.Contains(rust, "let (mut alias, mut n) = (other.clone(), ") {
		t.Fatalf("alias should be a copy of other's handle:\n%s", rust)
	}
}

func TestVarDeclaredChannelIsBare(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func use(c chan int) { c <- 3 }

func main() {
	var typed chan int = make(chan int, 1)
	var outer chan int
	copied := typed
	inner := outer
	go use(copied)
	fmt.Println(<-typed, inner == nil)
}
`)
	if !strings.Contains(rust, "let mut copied = typed.clone();") || !strings.Contains(rust, "let mut inner = outer.clone();") {
		t.Fatalf("a channel declared with var should be the bare channel:\n%s", rust)
	}
}

func TestVarDeclaredChannelFromReceiveIsBare(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

func main() {
	chans := make(chan chan int, 1)
	chans <- make(chan int, 1)
	var got = <-chans
	copied := got
	go func() { copied <- 1 }()
	<-got
}
`)
	if !strings.Contains(rust, "let mut copied = got.clone();") {
		t.Fatalf("the received channel should be the bare channel:\n%s", rust)
	}
	for _, line := range strings.Split(rust, "\n") {
		if strings.Contains(line, "let mut got") && strings.Contains(line, "Some(") {
			t.Fatalf("the received channel should not go into a cell:\n%s", line)
		}
	}
}

func TestVarDeclaredChannelInitializerReadsTheNameItShadows(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func main() {
	c := 2
	{
		var c = make(chan int, c)
		fmt.Println(cap(c))
	}
	fmt.Println(c)
}
`)
	// The capacity is checked, as makechan checks it.
	if !strings.Contains(rust, "new_buffered({ let __cap = (((*c.borrow().as_ref().unwrap())) as usize) as isize;") {
		t.Fatalf("the capacity should read the outer c's cell:\n%s", rust)
	}
}

func TestBlockDeclaredChannelLeavesTheOuterVariable(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func main() {
	x := 5
	{
		var x = make(chan int, 1)
		x <- 1
		fmt.Println(<-x)
	}
	x++
	fmt.Println(x)
}
`)
	if strings.Contains(rust, "{ x += 1; }") {
		t.Fatalf("the outer x is an int in a cell after the block:\n%s", rust)
	}
}

func TestParallelAssignmentToBareChannelIsBare(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func main() {
	other := make(chan int, 1)
	c, n := make(chan int, 1), 0
	c, n = other, 1
	c <- n
	fmt.Println(<-other)
}
`)
	if !strings.Contains(rust, "let __tmp_0 = other.clone();") || !strings.Contains(rust, "c = __tmp_0;") {
		t.Fatalf("the channel should be assigned bare:\n%s", rust)
	}
}

func TestParallelShortDeclChannelReadsTheChannelItShadows(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func main() {
	c := make(chan int, 1)
	{
		c, n := c, 1
		c <- n
		fmt.Println(<-c)
	}
}
`)
	if !strings.Contains(rust, "let (mut c, mut n) = (c.clone(), ") || strings.Contains(rust, "c.borrow()") {
		t.Fatalf("the initializer should read the outer bare c:\n%s", rust)
	}
}

func TestVarDeclaredChannelFromMapLookupIsTheChannel(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func main() {
	m := map[string]chan int{"c": make(chan int, 1)}
	var got = m["c"]
	copied := got
	copied <- 1
	fmt.Println(<-m["c"])
}
`)
	if !strings.Contains(rust, "let mut got = { let __channel_cell = ") || !strings.Contains(rust, "let mut copied = got.clone();") {
		t.Fatalf("got should be the channel the map holds, not its cell:\n%s", rust)
	}
}

func TestCommaOkMapLookupIntoBareChannelReadsTheChannel(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func main() {
	chans := make(chan chan int, 1)
	chans <- make(chan int, 1)
	var c = <-chans
	m := map[string]chan int{"c": make(chan int, 1)}
	var ok bool
	c, ok = m["c"]
	c <- 1
	fmt.Println(<-c, ok)
	c, n := nil, 2
	fmt.Println(c == nil, n)
}
`)
	if !strings.Contains(rust, "c = { let __channel_cell = __tmp_0; let __channel = __channel_cell.borrow().as_ref().cloned().unwrap_or_default(); __channel };") {
		t.Fatalf("c should take the channel out of the map's cell:\n%s", rust)
	}
	if !strings.Contains(rust, "(Default::default(), ") {
		t.Fatalf("c, n := nil, 2 should write the nil channel for c:\n%s", rust)
	}
}
