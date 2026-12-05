// A router of handlers: a HandlerFunc type with a method, middlewares that
// wrap the handler read out of the route map, a handler with state behind a
// pointer, and errors told apart with errors.Is.
package main

import (
	"errors"
	"fmt"
	"sort"
	"strings"
)

type Request struct {
	Path   string
	Method string
	Header map[string]string
}

type Response struct {
	Status int
	Body   strings.Builder
}

type Handler interface {
	Serve(*Response, *Request)
}

type HandlerFunc func(*Response, *Request)

func (f HandlerFunc) Serve(w *Response, r *Request) { f(w, r) }

type Middleware func(Handler) Handler

type Router struct {
	routes map[string]Handler
	mw     []Middleware
	hits   map[string]int
}

func NewRouter() *Router {
	return &Router{routes: map[string]Handler{}, hits: map[string]int{}}
}

func (rt *Router) Handle(method, path string, h Handler) {
	rt.routes[method+" "+path] = h
}

func (rt *Router) HandleFunc(method, path string, f func(*Response, *Request)) {
	rt.Handle(method, path, HandlerFunc(f))
}

func (rt *Router) Use(m Middleware) { rt.mw = append(rt.mw, m) }

var ErrNotFound = errors.New("not found")

func (rt *Router) Dispatch(r *Request) (*Response, error) {
	h, ok := rt.routes[r.Method+" "+r.Path]
	if !ok {
		return &Response{Status: 404}, fmt.Errorf("%s %s: %w", r.Method, r.Path, ErrNotFound)
	}
	for i := len(rt.mw) - 1; i >= 0; i-- {
		h = rt.mw[i](h)
	}
	w := &Response{Status: 200}
	h.Serve(w, r)
	rt.hits[r.Path]++
	return w, nil
}

func logging(prefix string, log *[]string) Middleware {
	return func(next Handler) Handler {
		return HandlerFunc(func(w *Response, r *Request) {
			*log = append(*log, prefix+" "+r.Method+" "+r.Path)
			next.Serve(w, r)
			*log = append(*log, fmt.Sprintf("%s done %d", prefix, w.Status))
		})
	}
}

func auth(next Handler) Handler {
	return HandlerFunc(func(w *Response, r *Request) {
		if r.Header["token"] != "secret" {
			w.Status = 401
			w.Body.WriteString("denied")
			return
		}
		next.Serve(w, r)
	})
}

type counter struct{ n int }

func (c *counter) Serve(w *Response, r *Request) {
	c.n++
	fmt.Fprintf(&w.Body, "count=%d", c.n)
}

func main() {
	var log []string
	rt := NewRouter()
	rt.Use(logging("A", &log))
	rt.Use(auth)
	rt.HandleFunc("GET", "/hello", func(w *Response, r *Request) {
		w.Body.WriteString("hello " + r.Header["user"])
	})
	c := &counter{}
	rt.Handle("POST", "/count", c)
	reqs := []*Request{
		{"/hello", "GET", map[string]string{"token": "secret", "user": "ann"}},
		{"/hello", "GET", map[string]string{}},
		{"/count", "POST", map[string]string{"token": "secret"}},
		{"/count", "POST", map[string]string{"token": "secret"}},
		{"/missing", "GET", nil},
	}
	for _, r := range reqs {
		w, err := rt.Dispatch(r)
		if errors.Is(err, ErrNotFound) {
			fmt.Println(w.Status, err)
			continue
		}
		fmt.Println(w.Status, w.Body.String())
	}
	fmt.Println(strings.Join(log, "; "))
	paths := make([]string, 0)
	for p, n := range rt.hits {
		paths = append(paths, fmt.Sprintf("%s:%d", p, n))
	}
	sort.Strings(paths)
	fmt.Println(paths, c.n)
}
