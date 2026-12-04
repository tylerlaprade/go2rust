package main

import (
	"strings"
	"testing"
)

// chs[i] = make(chan int) stores the channel into the element, as any
// element assignment does, and a struct with an array of channels prints
// each channel as an address (#631).
func TestChannelStoredIntoAnElement(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type hub struct{ outs [2]chan int }

func main() {
	chs := make([]chan int, 2)
	chs[1] = make(chan int, 1)
	var arr [2]chan int
	arr[0] = make(chan int, 1)
	fmt.Println(chs[0] == nil, arr[1] == nil, hub{})
}
`)
	for _, want := range []string{
		"let __rhs = GoChannel::<i64>::new_buffered(1 as usize); (*chs",
		"let __rhs = GoChannel::<i64>::new_buffered(1 as usize); (*arr",
		`__v.iter().map(|__c| format!("{:p}", __c as *const _))`,
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
}
