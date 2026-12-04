// A package-level pointer, the program's own or another package's such as
// time.UTC, is the pointer it holds in a struct field, a slice, an array, a
// map value, a channel or an interface, and reading it doesn't keep its
// variable locked while a call later in the same expression reads it too.
package main

import (
	"fmt"
	"time"
)

type Config struct{ Name string }

var Default = &Config{"default"}

func current() *Config { return Default }

type Cal struct {
	loc  *time.Location
	Locs []*time.Location
	cfg  *Config
}

func pick() *time.Location { return time.UTC }

func main() {
	both := []*Config{Default, current()}
	pair := [2]*Config{current(), Default}
	byName := map[string]*Config{"d": Default, "c": current()}
	fmt.Println(both[0] == both[1], pair[0] == pair[1], byName["d"] == byName["c"], both[0].Name)
	c := Cal{loc: time.UTC, cfg: Default}
	c.Locs = append(c.Locs, time.UTC, pick())
	m := map[string]*time.Location{"utc": time.UTC}
	m["again"] = time.UTC
	list := []*time.Location{time.UTC, pick()}
	ch := make(chan *time.Location, 1)
	ch <- time.UTC
	var iface fmt.Stringer = time.UTC
	t := time.Date(2026, 1, 2, 3, 4, 5, 0, time.UTC)
	fmt.Println(c.loc, c.cfg == Default, len(c.Locs), m["utc"], list[0] == list[1], <-ch == time.UTC, iface, t.Location() == time.UTC)
	Default = &Config{"replaced"}
	fmt.Println(c.cfg.Name, current().Name, both[0].Name)

	// The same in a goroutine, so every value is behind a lock.
	done := make(chan string)
	go func() {
		got := []*Config{Default, current()}
		done <- fmt.Sprint(got[0] == got[1], got[0].Name, []*time.Location{time.UTC, pick()}[1])
	}()
	fmt.Println(<-done)
}
