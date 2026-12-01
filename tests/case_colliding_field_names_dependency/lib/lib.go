package lib

type inner struct{ Value int }

// Public embeds inner beside an exported Inner field.
type Public struct {
	inner
	Inner int
}

func New(v, i int) Public { return Public{inner{v}, i} }
