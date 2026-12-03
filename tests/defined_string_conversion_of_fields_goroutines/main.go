package main

import "fmt"

// A defined string type with methods converted from a struct field: of a
// variable, a pointer, a parameter, a receiver, a nested struct, a slice
// element and a map value.
type Node interface{ Show() string }
type Var string

func (v Var) Show() string { return "var " + string(v) }

type Token struct{ Text string }
type Outer struct {
	Tok  Token
	PTok *Token
	Toks []Token
}

func (t Token) AsVar() Var   { return Var(t.Text) }
func (t *Token) PVar() Var   { return Var(t.Text) }
func fromParam(t Token) Node { return Var(t.Text) }

// The same program with a goroutine, so every value is behind a lock.
func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done

	t := Token{"x"}
	p := &Token{"p"}
	o := Outer{Tok: Token{"o"}, PTok: &Token{"op"}, Toks: []Token{{"s0"}}}
	m := map[string]Token{"k": {"m"}}
	v := Var(t.Text)
	var b Node = Var(p.Text)
	fmt.Println(v, b.Show(), Var(o.Tok.Text), Var(o.PTok.Text), Var(o.Toks[0].Text), Var(m["k"].Text))
	fmt.Println(t.AsVar(), p.PVar(), fromParam(t).Show())
	vs := []Var{Var(t.Text), Var(p.Text)}
	mv := map[Var]int{Var(o.Tok.Text): 1}
	fmt.Println(vs, mv)
}
