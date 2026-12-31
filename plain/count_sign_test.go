package plain

import (
	"strings"
	"testing"
)

func TestNumberTestedForItsSignStaysSigned(t *testing.T) {
	for test, want := range map[string]string{
		"n < 0": "isize", "n <= 0": "isize", "n >= 0": "isize", "0 > n": "isize", "0 >= n": "isize", "0 <= n": "isize",
		"n > 0": "usize", "n == 0": "usize", "0 < n": "usize", "n < 1": "usize",
	} {
		p := checked(t, "package main\nimport \"fmt\"\nfunc holds(n int) bool { return "+test+" }\nfunc main() { fmt.Println(holds(1)) }")
		rust := rendered(Emit(p))
		if !strings.Contains(rust, "n: "+want) {
			t.Errorf("%s should keep n as %s: %s", test, want, rust)
		}
	}
}
