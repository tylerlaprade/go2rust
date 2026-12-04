package main

import (
	"strings"
	"testing"
)

// &c of a struct value receiver points at the method's own copy, so a
// builder's `c.Retries = n; return &c` returns a *Config and leaves the
// caller's value alone, and a field written through the pointer is read
// back from c.
func TestStructValueReceiverAddressPointsAtTheMethodsCopy(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type Config struct{ Retries int }

func (c Config) WithRetries(n int) *Config {
	c.Retries = n
	return &c
}

func (c Config) Doubled() int {
	p := &c
	p.Retries *= 2
	return c.Retries
}

func main() {
	base := Config{Retries: 1}
	fmt.Println(base.WithRetries(3).Retries, base.Doubled(), base.Retries)
}
`)
	for _, want := range []string{
		"let mut __self = self.__go_value_clone();",
		"Rc::new(RefCell::new(Some(__self.clone())))",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("expected %q in:\n%s", want, rust)
		}
	}
	if strings.Contains(rust, "\n        __self.clone()\n") {
		t.Fatalf("&c returned the receiver's copy instead of a pointer to it:\n%s", rust)
	}
	doubled := rust[strings.Index(rust, "fn doubled"):]
	if !strings.Contains(doubled[:strings.Index(doubled, "\n    }")], "let mut __self = self.__go_value_clone();") {
		t.Fatalf("a method that only takes &c must work on a copy:\n%s", doubled)
	}
}
