package main

var c1 = c2 + 1
var c2 = len("c")
var _ = func() int { println("blank c"); return 0 }()

func init() { println("init c", c1) }

// A deferred function literal that recovers is named by its place in
// the package, which must not be its token.Pos.
func safe(f func()) (err any) {
	defer func() { err = recover() }()
	f()
	return nil
}
