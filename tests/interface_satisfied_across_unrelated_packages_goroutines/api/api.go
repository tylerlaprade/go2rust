// Package api counts through a Storer. It does not import store.
package api

type Storer interface {
	Put(k string, v int)
	Get(k string) (int, bool)
}

type Service struct{ S Storer }

func (s *Service) Incr(k string) int {
	v, _ := s.S.Get(k)
	s.S.Put(k, v+1)
	return v + 1
}

func Total(stores []Storer, k string) int {
	total := 0
	for _, s := range stores {
		v, _ := s.Get(k)
		total += v
	}
	return total
}
