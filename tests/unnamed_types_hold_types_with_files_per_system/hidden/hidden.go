package hidden

type inner struct{ name string }

type Outer struct{ inner }

func New(name string) Outer { return Outer{inner{name}} }
