package main

import (
	"bytes"
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"runtime"
	"strings"
	"testing"
)

const keepsAPointer = `package main

type pair struct{ a, b int }

var kept *int

func keep(p *int) {
	kept = p
}

func deeper(n int) int {
	var room pair
	fill(&room, n)
	if n == 0 {
		return room.b
	}
	return deeper(n-1) + room.a
}

func fill(p *pair, n int) {
	p.a, p.b = n, n+1
}

func peek() int {
	return *kept
}

func poke() {
	*kept = 5
}
`

var pointersKeptTooLong = []struct {
	name, body, answer, stoppedIn string
}{
	{"read after the function returned", `
func lend() { variable := 41; keep(&variable) }
func main() { lend(); deeper(3); println(peek()) }
`, "41\n", "main.peek"},
	{"written after the function returned", `
func lend() { variable := 41; keep(&variable) }
func main() { lend(); deeper(3); poke(); println(peek()) }
`, "5\n", "main.poke"},
	{"read in the next turn of a loop", `
func main() {
	for i := range 2 {
		if i == 1 { println(peek()) }
		variable := 41 + i
		keep(&variable)
	}
}
`, "41\n", "main.peek"},
	{"read after a recovered panic left its function", `
func lend() { variable := 41; keep(&variable); panic("left") }
func tries() { defer func() { recover() }(); lend() }
func main() { tries(); deeper(3); println(peek()) }
`, "41\n", "main.peek"},
	{"read by another goroutine", `
func lend(done chan bool) { variable := 41; keep(&variable) }
func main() {
	done := make(chan bool)
	lend(done)
	go func() { println(peek()); done <- true }()
	<-done
}
`, "41\n", "main.peek"},
	{"kept from a parameter", `
func lend(variable int) { keep(&variable) }
func main() { lend(41); deeper(3); println(peek()) }
`, "41\n", "main.peek"},
	{"kept from a result", `
func lend() (variable int) { variable = 41; keep(&variable); return }
func main() { lend(); deeper(3); println(peek()) }
`, "41\n", "main.peek"},
	{"kept from an if statement", `
func lend() { if variable := 41; true { keep(&variable) } }
func main() { lend(); deeper(3); println(peek()) }
`, "41\n", "main.peek"},
}

func TestAWatchedProgramStopsWhereAPointerOutlivesItsVariable(t *testing.T) {
	if testing.Short() {
		t.Skip("builds translated programs")
	}
	t.Setenv(addressedVariablesSetting, string(addressedWatched))
	t.Setenv("CARGO_TARGET_DIR", t.TempDir())
	cache := t.TempDir()
	for _, c := range pointersKeptTooLong {
		for _, believed := range []bool{false, true} {
			t.Run(fmt.Sprintf("%s believed %v", c.name, believed), func(t *testing.T) {
				src, out := t.TempDir(), t.TempDir()
				for name, text := range map[string]string{"go.mod": "module keeps\n\ngo 1.27\n", "main.go": keepsAPointer + c.body} {
					if err := os.WriteFile(filepath.Join(src, name), []byte(text), 0o644); err != nil {
						t.Fatal(err)
					}
				}
				translators, formatter, err := planForTargets(src, "", cache, []string{runtime.GOOS + "/" + runtime.GOARCH})
				if err != nil {
					t.Fatal(err)
				}
				if believed {
					translators[0].kept["keeps.keep"] = []bool{false}
				}
				if err := translateCrates(translators, out, formatter); err != nil {
					t.Fatal(err)
				}
				build := exec.Command("cargo", "run", "-q")
				build.Dir = out
				var stderr bytes.Buffer
				build.Stderr = &stderr
				err = build.Run()
				got := stderr.String()
				if !believed {
					if err != nil || !strings.HasSuffix(got, c.answer) {
						t.Fatalf("%v, printing:\n%s", err, got)
					}
					return
				}
				line := 1 + strings.Count(keepsAPointer+c.body[:strings.Index(c.body, "variable")], "\n")
				if err == nil || !strings.Contains(got, "a pointer outlived its variable, ") || !strings.Contains(got, fmt.Sprintf("main.go:%d:", line)) || !strings.Contains(got, c.stoppedIn+"(") {
					t.Fatalf("%v, where %s should have stopped at the variable on line %d, printing:\n%s", err, c.stoppedIn, line, got)
				}
			})
		}
	}
}
