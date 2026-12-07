// A return of several results that read the same variable or struct, or
// call a method of it: each result is read in turn, and what one read
// takes is let go before the next one is read.
package main

import (
	"fmt"
	"strings"
)

type Response struct {
	Status int
	Body   strings.Builder
}

type Counter struct {
	n    int
	name string
}

func (c *Counter) bump() int {
	c.n++
	return c.n
}

func (c *Counter) Next() (int, string) {
	return c.bump(), c.name
}

func serve(path string) (int, string, error) {
	w := &Response{Status: 200}
	fmt.Fprintf(&w.Body, "hello %s", path)
	if path == "" {
		w.Status = 404
		return w.Status, w.Body.String(), fmt.Errorf("empty path, status %d", w.Status)
	}
	return w.Status, w.Body.String(), nil
}

func split(r Response) (int, string, int) {
	return r.Status, r.Body.String(), r.Status + len(r.Body.String())
}

func main() {
	fmt.Println(serve("/a"))
	fmt.Println(serve(""))
	c := &Counter{n: 1, name: "c"}
	fmt.Println(c.Next())
	fmt.Println(c.Next())
	var r Response
	r.Status = 7
	r.Body.WriteString("xyz")
	fmt.Println(split(r))
	pair := func(xs []int) (int, int, []int) {
		return xs[0], len(xs), append(xs, xs[0])
	}
	fmt.Println(pair([]int{4, 5}))
}
