package pointers

type Named struct{ name string }

func (n *Named) Name() string { return n.name }

type Inner struct{ *Named }
