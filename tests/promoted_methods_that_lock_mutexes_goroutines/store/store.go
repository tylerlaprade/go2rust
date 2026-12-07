package store

import (
	"sort"

	"example.com/promotedlocks/events"
)

type Store[V any] struct {
	*events.Bus
	data map[string]V
}

func New[V any]() *Store[V] {
	return &Store[V]{Bus: events.NewBus(), data: map[string]V{}}
}

func (s *Store[V]) Put(k string, v V) {
	_, exists := s.data[k]
	s.data[k] = v
	kind := events.Created
	if exists {
		kind = events.Updated
	}
	s.Emit(events.Event{Kind: kind, Key: k, Data: v})
}

func (s *Store[V]) Delete(k string) bool {
	if _, ok := s.data[k]; !ok {
		return false
	}
	delete(s.data, k)
	s.Emit(events.Event{Kind: events.Deleted, Key: k})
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
