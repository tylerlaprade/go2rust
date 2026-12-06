package shapes

// Named things have a name.
type Named interface {
	Name() string
}

// Sized things have a size.
type Sized interface {
	Size() int
}

// Item embeds both, each a trait of its own.
type Item interface {
	Named
	Sized
}

type Box struct {
	Label string
	Width int
	Cost  int
}

func (b Box) Name() string { return b.Label }
func (b Box) Size() int    { return b.Width * b.Width }
func (b Box) Price() int   { return b.Cost }

type Bag struct {
	Label string
}

func (b Bag) Name() string { return b.Label }
func (b Bag) Size() int    { return 1 }
