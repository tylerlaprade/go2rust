// Package ops applies operations.
package ops

type Op interface {
	Apply(n int) int
	Name() string
}

func Run(n int, list ...Op) int {
	for _, op := range list {
		n = op.Apply(n)
	}
	return n
}
