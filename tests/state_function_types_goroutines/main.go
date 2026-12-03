package main

import (
	"fmt"
	"strings"
)

// A function type that returns itself, the state function idiom of
// hand-written lexers: each state does its work and returns the next one.
type lexer struct {
	input string
	pos   int
	items []string
}

type stateFn func(*lexer) stateFn

func lexText(l *lexer) stateFn {
	if l.pos >= len(l.input) {
		return nil
	}
	if l.input[l.pos] == '{' {
		return lexAction
	}
	start := l.pos
	for l.pos < len(l.input) && l.input[l.pos] != '{' {
		l.pos++
	}
	l.items = append(l.items, "text:"+l.input[start:l.pos])
	return lexText
}

func lexAction(l *lexer) stateFn {
	end := strings.IndexByte(l.input[l.pos:], '}')
	l.items = append(l.items, "action:"+l.input[l.pos+1:l.pos+end])
	l.pos += end + 1
	return lexText
}

func run(l *lexer) {
	for state := lexText; state != nil; {
		state = state(l)
	}
}

// A counter as a chain of closures.
type step func() step

func countdown(n int, out *[]int) step {
	return func() step {
		*out = append(*out, n)
		if n == 0 {
			return nil
		}
		return countdown(n-1, out)
	}
}

type machine struct {
	state step
}

// The same program with a goroutine, so every value is behind a lock.
func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done

	l := &lexer{input: "hello {name} and {age}!"}
	run(l)
	fmt.Println(strings.Join(l.items, "|"))

	var s stateFn = lexAction
	fmt.Println(s != nil, s(&lexer{input: "{x}"}) != nil)

	var seen []int
	m := machine{state: countdown(3, &seen)}
	for m.state != nil {
		m.state = m.state()
	}
	fmt.Println(seen)

	states := map[string]stateFn{"text": lexText, "action": lexAction}
	l2 := &lexer{input: "{a}b"}
	next := states["action"](l2)
	fmt.Println(next != nil, l2.items)
}
