package main

import "fmt"

// Fields whose names differ only in case, n and N or in and In, are two
// fields, in literals, reads, writes, methods and printing (#387). A
// goroutine writes both.
type pair struct {
	n string
	N string
}

type io struct {
	in  int
	In  int
	out []string
	Out []string
}

func (p *pair) swap() { p.n, p.N = p.N, p.n }

func (p pair) both() string { return p.n + p.N }

type wrapper struct {
	pair
	label string
	Label string
}

func main() {
	fmt.Println(pair{"a", "b"})
	p := pair{n: "x", N: "y"}
	p.swap()
	fmt.Println(p.n, p.N, p.both())
	fmt.Printf("%+v\n", p)

	v := io{in: 1, In: 2, out: []string{"o"}}
	v.Out = append(v.Out, "O1", "O2")
	v.in += 10
	fmt.Println(v.in, v.In, len(v.out), len(v.Out))

	w := wrapper{pair: pair{"1", "2"}, label: "l", Label: "L"}
	fmt.Println(w.n, w.N, w.label, w.Label, w.both())
	m := map[pair]int{{"k", "K"}: 3}
	fmt.Println(m[pair{"k", "K"}], m[pair{"K", "k"}])

	done := make(chan pair)
	go func() {
		q := pair{n: "low"}
		q.N = "HIGH"
		done <- q
	}()
	q := <-done
	fmt.Println(q.n, q.N, q)
}
