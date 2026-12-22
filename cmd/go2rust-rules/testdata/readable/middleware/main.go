package main

import (
	"fmt"
	"strings"
)

type Request struct {
	Path string
	User string
}

type Handler func(req Request) (string, error)

type Middleware func(next Handler) Handler

type Option func(*Router)

type Router struct {
	routes  map[string]Handler
	chain   []Middleware
	prefix  string
	onError func(error) string
}

func WithPrefix(prefix string) Option {
	return func(r *Router) { r.prefix = prefix }
}

func WithMiddleware(chain ...Middleware) Option {
	return func(r *Router) { r.chain = append(r.chain, chain...) }
}

func NewRouter(options ...Option) *Router {
	r := &Router{
		routes:  map[string]Handler{},
		onError: func(err error) string { return "error: " + err.Error() },
	}
	for _, option := range options {
		option(r)
	}
	return r
}

func (r *Router) Handle(path string, handler Handler) {
	for i := len(r.chain) - 1; i >= 0; i-- {
		handler = r.chain[i](handler)
	}
	r.routes[r.prefix+path] = handler
}

func (r *Router) Serve(req Request) string {
	handler, ok := r.routes[req.Path]
	if !ok {
		return "not found"
	}
	body, err := handler(req)
	if err != nil {
		return r.onError(err)
	}
	return body
}

func counting(counts map[string]int) Middleware {
	return func(next Handler) Handler {
		return func(req Request) (string, error) {
			counts[req.Path]++
			return next(req)
		}
	}
}

func signedIn(next Handler) Handler {
	return func(req Request) (string, error) {
		if req.User == "" {
			return "", fmt.Errorf("%s needs a user", req.Path)
		}
		return next(req)
	}
}

func sequence(start int) func() int {
	next := start
	return func() int {
		defer func() { next++ }()
		return next
	}
}

type Greeter struct{ greeting string }

func (g Greeter) Greet(req Request) (string, error) {
	return g.greeting + ", " + req.User, nil
}

func main() {
	counts := map[string]int{}
	router := NewRouter(
		WithPrefix("/api"),
		WithMiddleware(counting(counts), signedIn),
	)
	ticket := sequence(100)
	router.Handle("/hello", Greeter{"Hello"}.Greet)
	router.Handle("/ticket", func(req Request) (string, error) {
		return fmt.Sprintf("%s has ticket %d", strings.ToUpper(req.User), ticket()), nil
	})

	for _, req := range []Request{
		{"/api/hello", "ada"},
		{"/api/ticket", "ada"},
		{"/api/ticket", "grace"},
		{Path: "/api/ticket"},
		{Path: "/missing"},
	} {
		fmt.Println(router.Serve(req))
	}
	fmt.Println(counts["/api/hello"], counts["/api/ticket"], len(counts))

	var later []func()
	for i := 0; i < 3; i++ {
		later = append(later, func() { fmt.Print(i, " ") })
	}
	for _, f := range later {
		f()
	}
	fmt.Println()
}
