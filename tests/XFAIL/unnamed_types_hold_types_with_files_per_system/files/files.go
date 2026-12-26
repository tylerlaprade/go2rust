package files

type Inner struct{}

func (Inner) Name() string { return "inner" }

type Outer struct{ Inner }
