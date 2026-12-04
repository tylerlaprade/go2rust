package main

import (
	"strings"
	"testing"
)

// go once.Do(func() {...}) clones the Once into the goroutine with the
// closure's captures; it used to be moved into the first goroutine.
func TestGoMethodCallWithClosureCapturesTheReceiver(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "sync"

func main() {
	var once sync.Once
	done := make(chan struct{})
	for i := 0; i < 2; i++ {
		go once.Do(func() { close(done) })
	}
	<-done
}
`)
	for _, want := range []string{
		"let once_thread = once.clone();",
		"let __once = once_thread.clone();",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
}
