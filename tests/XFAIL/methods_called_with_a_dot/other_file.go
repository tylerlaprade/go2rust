package main

func other(b *box) int { return b.elsewhere() + b.load2() }

func (b *box) elsewhere() int { return b.load() }

type boxMethodsInMain int

func (b *box) load2() int {
	n := boxMethodsInMain(b.value)
	n.add(1)
	return int(n)
}

func (n *boxMethodsInMain) add(m int) { *n += boxMethodsInMain(m) }

type boxMethodsInOtherFile struct{}
