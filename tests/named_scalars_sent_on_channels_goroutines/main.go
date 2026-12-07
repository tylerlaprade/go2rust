// Goroutines that send values of defined number and string types on
// channels: a state machine's states and the events that move it.
package main

import (
	"fmt"
	"sort"
	"sync"
)

type State int

const (
	Idle State = iota
	Running
	Done
)

func (s State) String() string {
	return [...]string{"idle", "running", "done"}[s]
}

type Event string

type Machine struct {
	mu    sync.Mutex
	state State
}

func (m *Machine) Advance() State {
	m.mu.Lock()
	defer m.mu.Unlock()
	if m.state < Done {
		m.state++
	}
	return m.state
}

func (m *Machine) Current() State {
	m.mu.Lock()
	defer m.mu.Unlock()
	return m.state
}

func main() {
	m := &Machine{}
	states := make(chan State)
	events := make(chan Event, 4)
	var wg sync.WaitGroup
	for i := 0; i < 3; i++ {
		wg.Add(1)
		go func() {
			defer wg.Done()
			states <- m.Advance()
			e := Event(fmt.Sprint("step", i))
			events <- e
		}()
	}
	go func() {
		wg.Wait()
		close(states)
		close(events)
	}()
	var got []string
	for s := range states {
		got = append(got, s.String())
	}
	sort.Strings(got)
	var evs []string
	for e := range events {
		evs = append(evs, string(e))
	}
	sort.Strings(evs)
	fmt.Println(got, evs, m.Current())

	done := make(chan State, 1)
	go func() {
		s := m.Current()
		select {
		case done <- s:
		}
	}()
	fmt.Println(<-done == Done)
}
