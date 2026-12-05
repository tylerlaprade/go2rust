package main

import (
	"strings"
	"testing"
)

// A method that begins l = l.get(), or reads its receiver only to call get,
// runs for a nil receiver when get does, as time's (*Location).lookup and
// String do. A call of one on a nil pointer panicked before the method ran.
func TestMethodHandingReceiverToNilAwareMethodRunsForNil(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type Location struct{ name string }

var utcLoc = Location{name: "UTC"}

func (l *Location) get() *Location {
	if l == nil {
		return &utcLoc
	}
	return l
}

func (l *Location) lookup() string {
	l = l.get()
	return l.name
}

func (l *Location) String() string { return l.get().name }

func (l *Location) Name() string { return l.name }

func main() {
	var l *Location
	fmt.Println(l.lookup(), l.String())
	m := &Location{name: "M"}
	fmt.Println(m.Name())
}
`)
	for _, helper := range []string{"fn __go_nil_recv_location_lookup(", "fn __go_nil_recv_location_string("} {
		if !strings.Contains(rust, helper) {
			t.Errorf("expected %s for the nil-safe method:\n%s", helper, rust)
		}
	}
	if strings.Contains(rust, "fn __go_nil_recv_location_name(") {
		t.Errorf("Name reads its receiver and should not run for nil:\n%s", rust)
	}
}
