//go:build !linux

package aliases

type Outer struct{ Other }

func New(name string) Outer { return Outer{Other{name}} }
