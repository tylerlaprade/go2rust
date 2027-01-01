package plain

import (
	"strings"
	"testing"
)

type expectedText struct {
	source string
	want   []string
	not    []string
}

func writesForms(t *testing.T, cases map[string]expectedText) {
	t.Helper()
	for name, c := range cases {
		out := Emit(checked(t, "package main\nimport \"fmt\"\n"+c.source))
		if len(out.Refusals) > 0 {
			t.Errorf("%s: %v", name, out.Refusals)
			continue
		}
		got := rendered(out)
		for _, want := range c.want {
			if !strings.Contains(got, want) {
				t.Errorf("%s: should have %q:\n%s", name, want, got)
			}
		}
		for _, not := range c.not {
			if strings.Contains(got, not) {
				t.Errorf("%s: should not have %q:\n%s", name, not, got)
			}
		}
	}
}
