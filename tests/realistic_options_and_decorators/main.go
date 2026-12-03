// A program of the everyday kind: functional options, a store wrapped in
// logging and caching decorators that embed its interface, generic filter
// and reduce, closures over a shared map, and a pointer String method on a
// defined float type.
package main

import (
	"errors"
	"fmt"
	"strings"
	"time"
)

type Server struct {
	host    string
	port    int
	timeout time.Duration
	tags    []string
}

type Option func(*Server)

func WithPort(p int) Option              { return func(s *Server) { s.port = p } }
func WithTimeout(d time.Duration) Option { return func(s *Server) { s.timeout = d } }
func WithTags(t ...string) Option        { return func(s *Server) { s.tags = append(s.tags, t...) } }

func NewServer(host string, opts ...Option) *Server {
	s := &Server{host: host, port: 80, timeout: time.Second}
	for _, o := range opts {
		o(s)
	}
	return s
}

func (s *Server) String() string {
	return fmt.Sprintf("%s:%d (%v) %v", s.host, s.port, s.timeout, s.tags)
}

type Store interface {
	Get(k string) (string, error)
	Set(k, v string)
}

type memStore struct{ m map[string]string }

func (m *memStore) Get(k string) (string, error) {
	v, ok := m.m[k]
	if !ok {
		return "", errors.New("missing " + k)
	}
	return v, nil
}
func (m *memStore) Set(k, v string) { m.m[k] = v }

type loggingStore struct {
	Store
	log []string
}

func (l *loggingStore) Get(k string) (string, error) {
	v, err := l.Store.Get(k)
	l.log = append(l.log, fmt.Sprintf("get %s -> %q %v", k, v, err))
	return v, err
}

type cachingStore struct {
	Store
	hits int
	c    map[string]string
}

func (c *cachingStore) Get(k string) (string, error) {
	if v, ok := c.c[k]; ok {
		c.hits++
		return v, nil
	}
	v, err := c.Store.Get(k)
	if err == nil {
		c.c[k] = v
	}
	return v, err
}

func Filter[T any](xs []T, keep func(T) bool) []T {
	var out []T
	for _, x := range xs {
		if keep(x) {
			out = append(out, x)
		}
	}
	return out
}

func Reduce[T, A any](xs []T, init A, f func(A, T) A) A {
	acc := init
	for _, x := range xs {
		acc = f(acc, x)
	}
	return acc
}

func counterFactory() func(string) func() int {
	counts := map[string]int{}
	return func(name string) func() int {
		return func() int {
			counts[name]++
			return counts[name]
		}
	}
}

type Temp float64

func (t *Temp) String() string { return fmt.Sprintf("%.1f°", float64(*t)) }

func main() {
	s := NewServer("localhost", WithPort(8080), WithTags("a", "b"), WithTimeout(2*time.Minute+30*time.Second), WithTags("c"))
	fmt.Println(s)
	fmt.Println(NewServer("example.com"))

	base := &memStore{m: map[string]string{"x": "1"}}
	ls := &loggingStore{Store: base}
	cs := &cachingStore{Store: ls, c: map[string]string{}}
	var st Store = cs
	st.Set("y", "2")
	for _, k := range []string{"x", "y", "x", "z", "y"} {
		v, err := st.Get(k)
		fmt.Print(v, " ", err != nil, "; ")
	}
	fmt.Println()
	fmt.Println(cs.hits, strings.Join(ls.log, " | "))

	nums := []int{1, 2, 3, 4, 5, 6, 7, 8, 9, 10}
	evens := Filter(nums, func(n int) bool { return n%2 == 0 })
	sum := Reduce(evens, 0, func(a, n int) int { return a + n })
	csv := Reduce(nums[:4], "", func(a string, n int) string {
		if a != "" {
			a += ","
		}
		return a + fmt.Sprint(n)
	})
	fmt.Println(evens, sum, csv)

	mk := counterFactory()
	a, b := mk("a"), mk("b")
	a()
	a()
	b()
	a2 := mk("a")
	fmt.Println(a(), b(), a2())

	temps := []*Temp{new(Temp), new(Temp)}
	*temps[0] = 21.5
	*temps[1] = -3
	fmt.Println(temps, *temps[0])
	t := Temp(10)
	fmt.Printf("%v %s\n", &t, &t)
}
