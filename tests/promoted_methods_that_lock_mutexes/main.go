package main

import (
	"fmt"
	"sort"
	"strings"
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

type Store[V any] struct {
	*Bus
	data map[string]V
}

func New[V any]() *Store[V] {
	return &Store[V]{Bus: NewBus(), data: map[string]V{}}
}

func (s *Store[V]) Put(k string, v V) {
	_, exists := s.data[k]
	s.data[k] = v
	kind := Created
	if exists {
		kind = Updated
	}
	s.Emit(Event{Kind: kind, Key: k, Data: v})
}

func (s *Store[V]) Delete(k string) bool {
	if _, ok := s.data[k]; !ok {
		return false
	}
	delete(s.data, k)
	s.Emit(Event{Kind: Deleted, Key: k})
	return true
}

func (s *Store[V]) Keys() []string {
	ks := make([]string, 0, len(s.data))
	for k := range s.data {
		ks = append(ks, k)
	}
	sort.Strings(ks)
	return ks
}

type Audit struct {
	lines []string
}

func (a *Audit) Record(e Event) {
	a.lines = append(a.lines, fmt.Sprintf("%v:%s", e.Kind, e.Key))
}

func main() {
	s := New[int]()
	var a Audit
	counts := map[Kind]int{}
	s.On(a.Record)
	s.On(func(e Event) { counts[e.Kind]++ })
	s.On(func(e Event) {
		if v, ok := e.Data.(int); ok && v > 10 {
			fmt.Println("big", e.Key, v)
		}
	})
	err := s.On(func(Event) {})
	fmt.Println(err)
	s.Put("a", 1)
	s.Put("b", 20)
	s.Put("a", 3)
	fmt.Println(s.Delete("b"), s.Delete("zz"), s.Keys())
	fmt.Println(strings.Join(a.lines, " "), counts[Created], counts[Updated], counts[Deleted])
	fmt.Println(len(s.History), s.History[1].Kind, s.History[2].Data, MaxListeners)
	close(s.Ch)
	var kinds []string
	for e := range s.Ch {
		kinds = append(kinds, e.Kind.String())
	}
	fmt.Println(kinds)
	var arr [MaxListeners]string
	fmt.Println(len(arr), Kind(1), fmt.Sprintf("%d %v", Deleted, Deleted))
}
