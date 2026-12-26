package main

import (
	"errors"
	"fmt"

	"unnamed_interface_fields_of_other_packages/options"
)

type nameResolver interface {
	FindName(name string) (int, error)
}

type numberResolver interface {
	FindNumber(number int) (string, error)
}

type writeOptions struct {
	Resolver interface {
		nameResolver
		numberResolver
		FindAll() []string
	}
}

type table map[string]int

func (t table) FindName(name string) (int, error) {
	n, ok := t[name]
	if !ok {
		return 0, errors.New("no name " + name)
	}
	return n, nil
}

func (t table) FindNumber(number int) (string, error) {
	for name, n := range t {
		if n == number {
			return "found " + name, nil
		}
	}
	return "", errors.New("no number")
}

func (t table) FindAll() []string { return nil }

type label string

func (l label) Label() string { return string(l) }

type constant struct{ value float64 }

func (c constant) Load() (float64, bool) { return c.value, true }

type thing int

func (t thing) Len() int { return int(t) }

func (t thing) Close() string { return fmt.Sprint("closed ", int(t)) }

func (t thing) Accept() string { return fmt.Sprint("accepted ", int(t)) }

func (t thing) Next() int { return int(t) + 1 }

func main() {
	for _, t := range []table{{"one": 1}, {"two": 2}} {
		w := writeOptions{Resolver: t}
		r := options.Read{Strict: true, Resolver: w.Resolver}
		fmt.Println(r.Describe())
	}
	fmt.Println(options.Read{}.Describe())
	fmt.Println(options.Pair{First: label("left"), Second: label("right")}.Labels())
	for _, p := range []*options.Pair{{Second: label("b"), First: label("a")}} {
		fmt.Println(p.Labels())
	}
	fmt.Println(options.Total(append(options.Lengths{thing(1), thing(2)}, thing(3))))
	fmt.Println(options.CloseAll(options.Closers{"door": thing(4)}))
	fmt.Println(options.Visitor("visit: ")(thing(5)))
	q := options.NewQueue()
	q <- thing(6)
	fmt.Println(options.Drain(q))
	fmt.Println(options.Boxed[float64]{Source: constant{1.5}}.Load())
}
