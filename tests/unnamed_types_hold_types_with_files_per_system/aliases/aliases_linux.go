package aliases

type Outer struct{ Inner }

func New(name string) Outer { return Outer{Inner{name}} }
