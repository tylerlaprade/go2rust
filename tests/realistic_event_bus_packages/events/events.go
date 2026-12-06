// Package events delivers topics to handlers.
package events

import (
	"fmt"
	"sort"
)

type Handler interface {
	Handle(topic string, data map[string]int) error
	Name() string
}

type Bus struct {
	subs map[string][]Handler
	errs []error
}

func NewBus() *Bus { return &Bus{subs: map[string][]Handler{}} }

func (b *Bus) Subscribe(topic string, hs ...Handler) {
	b.subs[topic] = append(b.subs[topic], hs...)
}

func (b *Bus) Publish(topic string, data map[string]int) int {
	n := 0
	for _, h := range b.subs[topic] {
		if err := h.Handle(topic, data); err != nil {
			b.errs = append(b.errs, fmt.Errorf("%s: %w", h.Name(), err))
			continue
		}
		n++
	}
	return n
}

func (b *Bus) Errors() []error { return b.errs }

func (b *Bus) Topics() []string {
	ts := make([]string, 0, len(b.subs))
	for t := range b.subs {
		ts = append(ts, t)
	}
	sort.Strings(ts)
	return ts
}
