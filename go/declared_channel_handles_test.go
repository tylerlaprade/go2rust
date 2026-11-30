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
