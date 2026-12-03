// A program of the everyday kind: an LRU cache over container/list with an
// eviction callback, errors wrapped with %w and errors.Join and matched
// with errors.Is and errors.As, a state machine driven by a table of maps,
// a tabwriter table, and os.Exit skipping a deferred call.
package main

import (
	"container/list"
	"errors"
	"fmt"
	"os"
	"strings"
	"text/tabwriter"
)

type entry struct {
	key   string
	value int
}

type LRU struct {
	cap   int
	ll    *list.List
	items map[string]*list.Element
	evict func(key string, value int)
}

func NewLRU(cap int) *LRU {
	return &LRU{cap: cap, ll: list.New(), items: make(map[string]*list.Element)}
}

func (c *LRU) Get(key string) (int, bool) {
	if el, ok := c.items[key]; ok {
		c.ll.MoveToFront(el)
		return el.Value.(*entry).value, true
	}
	return 0, false
}

func (c *LRU) Put(key string, value int) {
	if el, ok := c.items[key]; ok {
		el.Value.(*entry).value = value
		c.ll.MoveToFront(el)
		return
	}
	el := c.ll.PushFront(&entry{key, value})
	c.items[key] = el
	if c.ll.Len() > c.cap {
		last := c.ll.Back()
		c.ll.Remove(last)
		e := last.Value.(*entry)
		delete(c.items, e.key)
		if c.evict != nil {
			c.evict(e.key, e.value)
		}
	}
}

func (c *LRU) Keys() []string {
	var ks []string
	for el := c.ll.Front(); el != nil; el = el.Next() {
		ks = append(ks, el.Value.(*entry).key)
	}
	return ks
}

type NotFoundError struct{ Key string }

func (e NotFoundError) Error() string { return "not found: " + e.Key }
func (e NotFoundError) Is(target error) bool {
	t, ok := target.(NotFoundError)
	return ok && (t.Key == "" || t.Key == e.Key)
}

var ErrTimeout = errors.New("timeout")

func lookup(c *LRU, k string) error {
	if _, ok := c.Get(k); !ok {
		return fmt.Errorf("lookup %q: %w", k, NotFoundError{k})
	}
	return nil
}

type State int

const (
	Idle State = iota
	Running
	Done
)

var names = map[State]string{Idle: "idle", Running: "running", Done: "done"}

func (s State) String() string { return names[s] }

type Machine struct {
	state State
	log   []string
}

var transitions = map[State]map[string]State{
	Idle:    {"start": Running},
	Running: {"finish": Done, "pause": Idle},
}

func (m *Machine) Fire(ev string) error {
	next, ok := transitions[m.state][ev]
	if !ok {
		return fmt.Errorf("bad event %s in %v", ev, m.state)
	}
	m.log = append(m.log, fmt.Sprintf("%v->%v", m.state, next))
	m.state = next
	return nil
}

func main() {
	c := NewLRU(2)
	var evicted []string
	c.evict = func(k string, v int) { evicted = append(evicted, fmt.Sprintf("%s=%d", k, v)) }
	c.Put("a", 1)
	c.Put("b", 2)
	c.Get("a")
	c.Put("c", 3)
	c.Put("a", 10)
	c.Put("d", 4)
	v, ok := c.Get("a")
	fmt.Println(c.Keys(), evicted, v, ok)

	err := lookup(c, "zz")
	fmt.Println(err, errors.Is(err, NotFoundError{"zz"}), errors.Is(err, NotFoundError{"q"}))
	var nf NotFoundError
	fmt.Println(errors.As(err, &nf), nf.Key)
	joined := errors.Join(err, ErrTimeout, nil)
	fmt.Println(errors.Is(joined, ErrTimeout), strings.Count(joined.Error(), "\n"))
	multi := fmt.Errorf("both: %w and %w", ErrTimeout, NotFoundError{"x"})
	fmt.Println(multi, errors.Is(multi, ErrTimeout), errors.Is(multi, NotFoundError{"x"}))
	fmt.Println(errors.Unwrap(err) == NotFoundError{"zz"}, errors.Unwrap(multi))

	m := &Machine{}
	for _, ev := range []string{"start", "pause", "finish", "start", "finish", "start"} {
		if err := m.Fire(ev); err != nil {
			fmt.Println("error:", err)
		}
	}
	fmt.Println(m.state, m.log)

	w := tabwriter.NewWriter(os.Stdout, 0, 8, 2, ' ', tabwriter.AlignRight|tabwriter.Debug)
	fmt.Fprintln(w, "name\tqty\tprice\t")
	fmt.Fprintln(w, "apple\t3\t1.25\t")
	fmt.Fprintln(w, "watermelon\t12\t10.5\t")
	w.Flush()
	defer fmt.Println("not printed")
	if len(evicted) > 0 {
		fmt.Println("exiting")
		os.Exit(3)
	}
}
