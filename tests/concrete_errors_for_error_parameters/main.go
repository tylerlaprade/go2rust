package main

import (
	"fmt"

	"example.com/errarg/dep"
)

// Values of types that implement error, passed where an error is taken.

type E string

func (e E) Error() string { return "E:" + string(e) }

type P struct{ msg string }

func (p *P) Error() string { return "P:" + p.msg }

func newP(msg string) *P { return &P{msg} }

type Logger struct{ prefix string }

func (l Logger) Log(err error) string { return l.prefix + err.Error() }

func local(err error) string { return err.Error() }

func main() {
	// Another package's error parameters.
	fmt.Println(dep.Show(E("x")), dep.Show(&P{"y"}), dep.Show(newP("z")))
	fmt.Println(dep.ShowAll(E("1"), &P{"2"}, newP("3")))
	fmt.Println(dep.Same(newP("a"), newP("a")))

	// The package's own functions, methods and function values.
	l := Logger{"log: "}
	f := func(err error) string { return "f " + err.Error() }
	fmt.Println(local(E("a")), l.Log(E("m")), l.Log(newP("n")), f(E("c")), f(newP("d")))
	fmt.Println(dep.Show(fmt.Errorf("wrapped: %w", E("w"))))
}
