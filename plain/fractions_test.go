package plain

import (
	"strings"
	"testing"
)

func TestAConstantsNumberNeedsNoSuffix(t *testing.T) {
	for code, want := range map[string]string{
		`const part float32 = 0.2; func main() { fmt.Println(part) }`:                        "const PART: f32 = 0.2;",
		`const part = 0.25; func main() { fmt.Println(part) }`:                               "const PART: f64 = 0.25;",
		`const part float64 = -3; func main() { fmt.Println(part) }`:                         "const PART: f64 = -3.0;",
		`func main() { const part float32 = 1.5; fmt.Println(part) }`:                        "const PART: f32 = 1.5;",
		`const part = 1e100; func main() { x := float64(len("ab")); fmt.Println(x < part) }`: "const PART: f64 = 1e+100;",
	} {
		if rust := onOneLine(translated(t, code)); !strings.Contains(rust, want) {
			t.Errorf("%s lacks %q:\n%s", code, want, rust)
		}
	}
}
