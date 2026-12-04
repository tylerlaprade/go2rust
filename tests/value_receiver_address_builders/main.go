package main

import (
	"fmt"
	"strings"
)

type Config struct {
	Name    string
	Retries int
	Tags    []string
}

// Each With method works on its own copy of the receiver and returns a
// pointer to that copy, leaving the caller's Config as it was.
func (c Config) WithRetries(n int) *Config {
	c.Retries = n
	return &c
}

func (c Config) WithTag(t string) *Config {
	c.Tags = append(c.Tags, t)
	return &c
}

func (c Config) WithName(name string) *Config {
	p := &c
	p.Name = name
	return p
}

func (c *Config) String() string {
	return fmt.Sprintf("%s/%d/[%s]", c.Name, c.Retries, strings.Join(c.Tags, ","))
}

type Point struct{ X, Y int }

// Scaled changes the copy through a pointer and reads the copy back.
func (p Point) Scaled(k int) Point {
	q := &p
	q.X *= k
	q.Y *= k
	return p
}

func (p Point) Moved(dx int) (*Point, int) {
	ptr := &p
	ptr.X += dx
	return ptr, p.X
}

func main() {
	base := Config{Name: "svc"}
	a := base.WithRetries(3)
	b := a.WithTag("x").WithRetries(5)
	a.Name = "changed"
	c := b.WithName("renamed").WithTag("y")
	fmt.Println(base.String(), a, b, c)

	origin := Point{1, 2}
	fmt.Println(origin.Scaled(3), origin)
	moved, x := origin.Moved(10)
	moved.Y = 99
	fmt.Println(*moved, x, origin)
}
