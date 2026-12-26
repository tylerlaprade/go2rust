package pointers

type Outer struct{ Inner }

func New(name string) Outer { return Outer{Inner{&Named{name}}} }
