package main

import (
	"strings"
	"testing"
)

// fmt.Println(ch) prints the channel's address, or <nil>: GoChannel has no
// Display, so the channel is compared with the nil channel.
func TestChannelPrintsAsAddressOrNil(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func main() {
	var ch chan int
	fmt.Println(ch)
}
`)
	want := `{ let __chan = (ch).clone(); if __chan == Default::default() { "<nil>".to_string() } else { format!("{:p}", &__chan as *const _) } }`
	if !strings.Contains(rust, want) {
		t.Fatalf("missing %q:\n%s", want, rust)
	}
}
