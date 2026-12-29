package main

import (
	"fmt"
	"strings"
)

type Account struct {
	owner string
	cents int
}

func (a *Account) Deposit(cents int) int {
	a.cents += cents
	return a.cents
}

func (a *Account) Owner() string {
	if a == nil {
		return "nobody"
	}
	return a.owner
}

func (a Account) Show(prefix string, _ int, more ...string) string {
	return fmt.Sprint(prefix, a.owner, a.cents, more)
}

func (a Account) Same(a_, r string) string { return a.owner + a_ + r }

type Shower interface {
	Show(prefix string, _ int, more ...string) string
}

type Celsius float64

func (c Celsius) Above(limit Celsius) bool { return c > limit }

type Holder struct {
	Shower
	at    Account
	limit Celsius
}

type Pair[K comparable, V any] struct {
	key   K
	value V
}

func (p Pair[K, V]) With(value V) (K, V) { return p.key, value }

func (p *Pair[K, V]) Set(value V) { p.value = value }

const limit = 3

func (a *Account) Limit(limit int) int { return a.cents + limit }

func (a *Account) Stop() {
	fmt.Println("recovered", recover(), a.owner)
}

func try(name string, f func()) {
	defer func() { fmt.Println(name, recover()) }()
	f()
}

func stops(a *Account) {
	stop := a.Stop
	defer stop()
	a = &Account{owner: "later"}
	panic("stopped")
}

func deferred() {
	a := &Account{owner: "first"}
	v := Celsius(1)
	defer a.Stop()
	defer func(f func(Celsius) bool) { fmt.Println(f(1), v) }(v.Above)
	a = &Account{owner: "second"}
	v = 5
	done := make(chan int)
	go func(f func(int) int) { done <- f(1) }(a.Deposit)
	fmt.Println(a.owner, v, <-done)
}

func main() {
	a := &Account{owner: "Ada", cents: 5}
	deposit, owner := a.Deposit, a.Owner
	a = &Account{owner: "Bob"}
	fmt.Println(deposit(10), owner(), a.cents)

	v := Account{owner: "Eve", cents: 1}
	show, same := v.Show, v.Same
	v.owner, v.cents = "Mallory", 2
	fmt.Println(show("p", 0), show("p", 0, "x", "y"), same("a", "r"))

	c := Celsius(20)
	above := c.Above
	c = 1
	fmt.Println(above(10), c.Above(10))

	a = nil
	owner = a.Owner
	fmt.Println(owner())
	try("nil by value", func() { fmt.Println(a.Show) })
	var s Shower
	try("nil interface", func() { fmt.Println(s.Show) })
	s = v
	fromInterface := s.Show
	s = nil
	fmt.Println(fromInterface("i", 1, "z"))

	h := &Holder{Shower: Account{owner: "held"}, at: Account{owner: "at"}, limit: 7}
	promoted, inside, limitOf := h.Show, h.at.Deposit, h.limit.Above
	h.Shower, h.limit = Account{owner: "other"}, 9
	fmt.Println(promoted("h", 1), inside(4), h.at.cents, limitOf(8))
	h = nil
	try("nil holder", func() { fmt.Println(h.Show) })

	p := Pair[string, int]{"k", 1}
	with, set := p.With, p.Set
	set(8)
	p.key = "changed"
	k, n := with(2)
	fmt.Println(k, n, p.value)

	b := &Account{cents: 1}
	fmt.Println(b.Limit(limit), strings.Map(new(rot).turn, "abc"))
	express, dynamic, pointer := Account.Same, Shower.Show, (*Account).Deposit
	fmt.Println(express(v, "1", "2"), dynamic(v, "d", 1), pointer(b, 6), Holder.Show(Holder{Shower: v}, "e", 1))
	stops(b)
	deferred()
}

type rot struct{ by rune }

func (r *rot) turn(x rune) rune {
	r.by++
	return x + r.by
}
