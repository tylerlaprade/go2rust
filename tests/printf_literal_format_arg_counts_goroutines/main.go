// A literal format with fewer arguments than verbs, or more, prints as fmt
// does: %!d(MISSING) for a verb with no argument and %!(EXTRA ...) for the
// arguments left over. Such a call didn't build.
package main

import (
	"fmt"
	"os"
	"strings"
)

type Level int

func (l Level) String() string { return [...]string{"low", "high"}[l] }

func main() {
	fmt.Printf("%d %s\n", 1)
	fmt.Printf("%d\n", 1, 2)
	fmt.Printf("%v|%q|%x\n", "a", "b", 255, Level(1), 2.5)
	fmt.Printf("none\n", true)
	s := fmt.Sprintf("%s and %s", "one")
	t := fmt.Sprintf("%5.1f", 3.14159, "x")
	fmt.Println(s, "/", t)
	err := fmt.Errorf("code %d: %s", 404)
	fmt.Println(err)
	var sb strings.Builder
	fmt.Fprintf(&sb, "%v=%v ", "k")
	fmt.Fprintf(&sb, "%v=%v ", "k", "v", Level(0))
	fmt.Println(sb.String())
	fmt.Fprintf(os.Stdout, "%t %t\n", false)
	fmt.Println(fmt.Sprintf("%d%%", 50, 60))

	// Workers format their own lines with an argument missing.
	lines := make(chan string, 2)
	for i := range 2 {
		go func() { lines <- fmt.Sprintf("worker %d: %s", i) }()
	}
	got := []string{<-lines, <-lines}
	if got[0] > got[1] {
		got[0], got[1] = got[1], got[0]
	}
	fmt.Println(got)
}
