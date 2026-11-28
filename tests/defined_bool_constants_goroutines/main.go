package main

import "fmt"

// toggle is a defined bool type: true and false given to it, and its
// constants, are its values wherever they go (#386).
type toggle bool

type s struct {
	f toggle
	n int
}

const on toggle = true

func flip(t toggle) toggle { return !t }

func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done

	var t toggle = true
	u := toggle(false)
	var w toggle
	w = true
	fmt.Println(t, u, w, on, flip(true), flip(on))
	fmt.Println(s{true, 1}, s{f: false}, s{toggle(true), 2}, s{on, 3}, s{t, 4})
	m := map[string]toggle{"a": true}
	sl := []toggle{true, false}
	fmt.Println(m, sl, t == true, !t)
}
