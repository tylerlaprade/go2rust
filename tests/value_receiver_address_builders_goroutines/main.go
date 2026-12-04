package main

import (
	"fmt"
	"strings"
	"sync"
)

type Config struct {
	Name    string
	Retries int
	Tags    []string
}

func (c Config) WithRetries(n int) *Config {
	c.Retries = n
	return &c
}

func (c Config) WithTag(t string) *Config {
	c.Tags = append(c.Tags, t)
	return &c
}

func (c *Config) String() string {
	return fmt.Sprintf("%s/%d/[%s]", c.Name, c.Retries, strings.Join(c.Tags, ","))
}

type Point struct{ X, Y int }

func (p Point) Scaled(k int) Point {
	q := &p
	q.X *= k
	q.Y *= k
	return p
}

func main() {
	base := Config{Name: "svc"}
	results := make([]*Config, 4)
	var wg sync.WaitGroup
	for i := range results {
		wg.Add(1)
		go func(i int) {
			defer wg.Done()
			results[i] = base.WithRetries(i).WithTag(fmt.Sprint("t", i))
		}(i)
	}
	wg.Wait()
	for _, r := range results {
		fmt.Println(r)
	}
	fmt.Println(base.String())

	points := make(chan Point)
	origin := Point{1, 2}
	go func() {
		for k := 1; k <= 3; k++ {
			points <- origin.Scaled(k)
		}
		close(points)
	}()
	for p := range points {
		fmt.Println(p)
	}
	fmt.Println(origin)
}
