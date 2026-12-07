// A pointer to a slice element converted to its own pointer type,
// q := (*Config)(&out[i]), or to a type parameter's pointer constraint,
// p := PT(&out[i]), is the element's pointer: a pointer method called on it
// writes the element.
package main

import (
	"fmt"
	"strconv"
)

type Config struct {
	Port int
	Host string
}

func (c *Config) Reset() { *c = Config{Port: 80, Host: "localhost"} }
func (c *Config) Set(s string) error {
	p, err := strconv.Atoi(s)
	if err != nil {
		return err
	}
	c.Port = p
	return nil
}

type Settable[T any] interface {
	*T
	Reset()
	Set(string) error
}

func ParseAll[T any, PT Settable[T]](inputs []string) ([]T, []error) {
	out := make([]T, len(inputs))
	var errs []error
	for i, in := range inputs {
		p := PT(&out[i])
		p.Reset()
		if err := p.Set(in); err != nil {
			errs = append(errs, fmt.Errorf("input %d: %w", i, err))
		}
	}
	return out, errs
}

func main() {
	out := make([]Config, 3)
	for i := range out {
		q := (*Config)(&out[i])
		q.Reset()
	}
	out[1].Port = 5
	fmt.Printf("%+v\n", out)

	cfgs, errs := ParseAll[Config]([]string{"8080", "x", "9090"})
	fmt.Printf("%+v %v\n", cfgs, errs)
}
