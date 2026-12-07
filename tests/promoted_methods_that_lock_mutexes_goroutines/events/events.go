package events

import (
	"fmt"
	"sync"
)

const MaxListeners = 3

type Kind uint8

const (
	Created Kind = iota
	Updated
	Deleted
)

var kindNames = [...]string{"created", "updated", "deleted"}

func (k Kind) String() string { return kindNames[k] }

type Event struct {
	Kind Kind
	Key  string
	Data any
}

type Handler func(Event)

type Bus struct {
	mu        sync.Mutex
	listeners [MaxListeners]Handler
	n         int
	History   []Event
	Ch        chan Event
}

func NewBus() *Bus { return &Bus{Ch: make(chan Event, 16)} }

func (b *Bus) On(h Handler) error {
	b.mu.Lock()
	defer b.mu.Unlock()
	if b.n == MaxListeners {
		return fmt.Errorf("bus full (%d)", MaxListeners)
	}
	b.listeners[b.n] = h
	b.n++
	return nil
}

func (b *Bus) Emit(e Event) {
	b.mu.Lock()
	b.History = append(b.History, e)
	ls := b.listeners
	n := b.n
	b.mu.Unlock()
	for i := 0; i < n; i++ {
		ls[i](e)
	}
	b.Ch <- e
}
