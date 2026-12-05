package main

import "fmt"

// A nil *Location stands for UTC: get turns it into the default, and the
// other methods hand their receiver to get before reading it, as time's do.
type Location struct {
	name  string
	zones []zone
}

type zone struct {
	name   string
	offset int
}

var utcLoc = Location{name: "UTC"}

func (l *Location) get() *Location {
	if l == nil {
		return &utcLoc
	}
	return l
}

func (l *Location) String() string { return l.get().name }

func (l *Location) lookup(sec int64) (name string, offset int) {
	l = l.get()
	if len(l.zones) == 0 {
		return "UTC", 0
	}
	z := l.zones[int(sec)%len(l.zones)]
	return z.name, z.offset
}

func (l *Location) describe(sec int64) string {
	name, offset := l.lookup(sec)
	return fmt.Sprintf("%s (%s%+d)", l.String(), name, offset/3600)
}

type Time struct {
	sec int64
	loc *Location
}

func (t Time) Zone() (string, int) { return t.loc.lookup(t.sec) }

type Clock interface{ String() string }

type node struct {
	next *node
	val  int
}

func (n *node) Len() int {
	if n == nil {
		return 0
	}
	return 1 + n.next.Len()
}

func (n *node) Total() int { return n.sum(0) }

func (n *node) sum(acc int) int {
	if n == nil {
		return acc
	}
	return n.next.sum(acc + n.val)
}

func main() {
	var t Time
	fmt.Println(t.Zone())
	t.loc = &Location{name: "Mars", zones: []zone{{"MST", -7 * 3600}, {"MDT", -6 * 3600}}}
	fmt.Println(t.Zone())
	t.sec = 1
	fmt.Println(t.Zone())

	var l *Location
	fmt.Println(l.String(), l.get() == &utcLoc, l.describe(5))
	fmt.Println(t.loc.describe(4), t.loc)

	var c Clock = l
	fmt.Println(c.String(), c != nil)

	var list *node
	fmt.Println(list.Len(), list.Total())
	list = &node{val: 1, next: &node{val: 2, next: &node{val: 3}}}
	fmt.Println(list.Len(), list.Total())
}
