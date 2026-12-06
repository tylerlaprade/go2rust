// Each call of the func value sync.OnceValue or OnceValues returns gets
// its own copy of the first result: changing a struct result, or assigning
// an error result, does not change what the next call returns.
package main

import (
	"errors"
	"fmt"
	"sync"
)

type Config struct {
	Name  string
	Ports []int
	Debug bool
}

func load() Config {
	fmt.Println("loading")
	return Config{Name: "svc", Ports: []int{80, 443}}
}

func open() (*Config, error) {
	return &Config{Name: "ptr"}, errors.New("read only")
}

func main() {
	get := sync.OnceValue(load)
	c := get()
	c.Name = "changed"
	c.Debug = true
	fmt.Println(get().Name, get().Debug, c.Name)

	both := sync.OnceValues(open)
	p, err := both()
	p.Name = "shared"
	err = nil
	q, err2 := both()
	fmt.Println(q.Name, p == q, err, err2)
}
