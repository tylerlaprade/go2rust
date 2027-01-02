package aliases

type Inner struct{ name string }

func (i Inner) Name() string { return i.name }

type Other = Inner
