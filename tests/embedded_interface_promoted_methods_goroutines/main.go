package main

import "fmt"

// Structs that embed an interface promote its methods, through two
// levels, to implementations whose methods change their receivers; one
// overrides a method and calls the embedded one, and a nil embedded
// interface panics when a promoted method is called.
type Store interface {
	Get(k string) (string, bool)
	Set(k, v string)
	Len() int
}

type memStore struct {
	m    map[string]string
	sets int
}

func (s *memStore) Get(k string) (string, bool) { v, ok := s.m[k]; return v, ok }
func (s *memStore) Set(k, v string)             { s.sets++; s.m[k] = v }
func (s *memStore) Len() int                    { return len(s.m) }

type logStore struct {
	Store
	log []string
}

func (l *logStore) Set(k, v string) {
	l.log = append(l.log, "set "+k)
	l.Store.Set(k, v)
}

type countStore struct {
	Store
	gets int
}

func (c *countStore) Get(k string) (string, bool) {
	c.gets++
	return c.Store.Get(k)
}

type readOnly struct{ Store }

func (readOnly) Set(k, v string) { panic("read only: " + k) }

// The same program with a goroutine, so every value is behind a lock.
func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done

	mem := &memStore{m: map[string]string{}}
	ls := &logStore{Store: mem}
	cs := &countStore{Store: ls}
	var s Store = cs
	s.Set("a", "1")
	s.Set("b", "2")
	v, ok := s.Get("a")
	_, missing := s.Get("z")
	fmt.Println(v, ok, missing, s.Len(), cs.gets, mem.sets, ls.log)
	cs.Set("c", "3")
	fmt.Println(cs.Len(), ls.Len(), mem.Len())

	ro := readOnly{mem}
	fmt.Println(ro.Len())
	func() {
		defer func() { fmt.Println("recovered:", recover()) }()
		var rs Store = ro
		rs.Set("x", "y")
	}()
	var empty countStore
	func() {
		defer func() { fmt.Println("recovered:", recover() != nil) }()
		empty.Set("k", "v")
	}()
}
