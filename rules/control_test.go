package rules

import (
	"strings"
	"testing"
)

func TestRangeCallWithoutCaptures(t *testing.T) {
	rust := emitTypes(t, `package p
func run(seq func(func(int) bool)) {
	for n := range seq { println(n) }
}
`)
	if strings.Contains(rust, "{ \n") || !strings.Contains(rust, "gort::Func::get(&seq)(gort::Func::from(") {
		t.Errorf("unexpected range call:\n%s", rust)
	}
}
