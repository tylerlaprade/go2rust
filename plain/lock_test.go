package plain

import (
	"strings"
	"testing"
)

const pile = `package main
import ("fmt"; "sync")
type pile[T any] struct { mutex sync.Mutex; all []T }
func newPile[T any]() *pile[T] { return &pile[T]{sync.Mutex{}, make([]T, 0)} }
func (p *pile[T]) put(x T) { p.mutex.Lock(); defer p.mutex.Unlock(); p.all = append(p.all, x) }
func (p *pile[T]) size() int { p.mutex.Lock(); defer p.mutex.Unlock(); return len(p.all) }
`

func TestALockBesideAList(t *testing.T) {
	for source, wants := range map[string][]string{
		pile + `func (p *pile[T]) pop() (T, bool) { var t T; p.mutex.Lock(); defer p.mutex.Unlock(); if len(p.all) == 0 { return t, false }; t = p.all[len(p.all)-1]; p.all = p.all[:len(p.all)-1]; return t, true }
func main() { p := newPile[string](); p.put("a"); x, ok := p.pop(); fmt.Println(x, ok, p.size()) }`: {
			"use std::sync::Mutex;", "struct Pile<T> { all: Mutex<Vec<T>>, }", "Pile { all: Mutex::new(vec![]) }",
			"fn put(&self, x: T) {", "let mut all = self.all.lock().unwrap(); all.push(x);",
			"fn size(&self) -> isize {", "let all = self.all.lock().unwrap(); all.len() as isize", "let p = new_pile::<String>();",
		},
		`package main
import ("fmt"; "sync")
type count struct { sync.Mutex; n int }
func (c *count) add(n int) { c.Lock(); defer c.Unlock(); c.n += n }
func main() { var c count; c.add(2); c.add(3); c.Lock(); defer c.Unlock(); fmt.Println(c.n) }`: {
			"#[derive(Default)] struct Count { n: Mutex<isize>, }", "let mut guard = self.n.lock().unwrap(); *guard += n;", "let c: Count = Default::default();",
			"let n = c.n.lock().unwrap();",
		},
	} {
		out := Emit(checked(t, source))
		if len(out.Refusals) > 0 {
			t.Errorf("%s: %v", source, out.Refusals)
			continue
		}
		rust := onOneLine(rendered(out))
		for _, want := range wants {
			if !strings.Contains(rust, want) {
				t.Errorf("should have %q:\n%s", want, rust)
			}
		}
	}
}

func TestLocksThatDoNotCoverEveryUse(t *testing.T) {
	for name, rest := range map[string]string{
		"a use before the lock":             `func (p *pile[T]) bad() int { n := len(p.all); p.mutex.Lock(); defer p.mutex.Unlock(); return n }; func main() { fmt.Println(newPile[int]().bad()) }`,
		"a use without the lock":            `func (p *pile[T]) bad() int { return len(p.all) }; func main() { fmt.Println(newPile[int]().bad()) }`,
		"a use of another one's value":      `func (p *pile[T]) bad(q *pile[T]) int { p.mutex.Lock(); defer p.mutex.Unlock(); return len(q.all) }; func main() { fmt.Println(newPile[int]().bad(newPile[int]())) }`,
		"a lock let go before the end":      `func (p *pile[T]) bad() int { p.mutex.Lock(); p.mutex.Unlock(); return len(p.all) }; func main() { fmt.Println(newPile[int]().bad()) }`,
		"a lock in a branch":                `func (p *pile[T]) bad(b bool) int { if b { p.mutex.Lock(); defer p.mutex.Unlock() }; return len(p.all) }; func main() { fmt.Println(newPile[int]().bad(true)) }`,
		"a record that is copied":           `func main() { p := newPile[int](); q := *p; q.put(1); fmt.Println(p.size()) }`,
		"a panic caught with the lock held": `func (p *pile[T]) bad() int { defer func() { recover() }(); p.mutex.Lock(); defer p.mutex.Unlock(); panic("x") }; func main() { fmt.Println(newPile[int]().bad()) }`,
		"a pointer moved after the lock":    `func (p *pile[T]) bad(q *pile[T]) int { p.mutex.Lock(); defer p.mutex.Unlock(); p = q; return len(p.all) }; func main() { fmt.Println(newPile[int]().bad(newPile[int]())) }`,
	} {
		if out := Emit(checked(t, pile+rest)); len(out.Refusals) == 0 {
			t.Errorf("%s should be refused:\n%s", name, onOneLine(rendered(out)))
		}
	}
}

func TestDivisionThroughALock(t *testing.T) {
	out := Emit(checked(t, `package main
import ("fmt";"sync")
type count struct{sync.Mutex; n int}
func main(){var c count;c.Lock();defer c.Unlock();d:=2;c.n/=d;fmt.Println(c.n)}`))
	if len(out.Refusals) > 0 {
		t.Fatal(out.Refusals)
	}
	if rust := onOneLine(rendered(out)); !strings.Contains(rust, "*n = (*n).wrapping_div(d);") {
		t.Fatal(rust)
	}
}
