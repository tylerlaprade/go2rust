package main

import (
	"fmt"
	"strings"
)

// Interface methods may name a parameter _ or leave the names out; the
// types implementing them, and structs embedding the interface, forward
// every argument.
type Handler interface {
	Handle(_ string, n int) string
	Close(_ bool)
}

type Notifier interface {
	Notify(string, int) error
}

type upper struct{ closed int }

func (u *upper) Handle(s string, n int) string { return strings.Repeat(strings.ToUpper(s), n) }
func (u *upper) Close(bool)                    { u.closed++ }

type logged struct {
	Handler
	log []string
}

func (l *logged) Handle(s string, _ int) string {
	l.log = append(l.log, s)
	return l.Handler.Handle(s, 2)
}

type email struct{ sent []string }

func (e *email) Notify(to string, _ int) error {
	e.sent = append(e.sent, to)
	return nil
}

func main() {
	u := &upper{}
	var h Handler = u
	fmt.Println(h.Handle("ab", 3))
	h.Close(true)
	l := &logged{Handler: u}
	h = l
	fmt.Println(h.Handle("x", 9), l.log)
	h.Close(false)
	fmt.Println(u.closed)
	var n Notifier = &email{}
	fmt.Println(n.Notify("a@b", 1), n.(*email).sent)
}
