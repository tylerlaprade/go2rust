// A request router: handlers as an interface and as a func type, a
// middleware chain built by wrapping the handler in closures, path
// parameters, wrapped errors and a response body written with Fprintf.
package main

import (
	"errors"
	"fmt"
	"sort"
	"strconv"
	"strings"
)

type Request struct {
	Method string
	Path   string
	Params map[string]string
	Header map[string][]string
}

type Response struct {
	Status int
	Body   strings.Builder
	Header map[string]string
}

type Handler interface {
	Serve(w *Response, r *Request)
}

type HandlerFunc func(w *Response, r *Request)

func (f HandlerFunc) Serve(w *Response, r *Request) { f(w, r) }

type Middleware func(Handler) Handler

type route struct {
	method   string
	segments []string
	h        Handler
}

type Router struct {
	routes []route
	mw     []Middleware
	log    []string
}

func (rt *Router) Handle(method, pattern string, h Handler) {
	rt.routes = append(rt.routes, route{method, strings.Split(strings.Trim(pattern, "/"), "/"), h})
}

func (rt *Router) HandleFunc(method, pattern string, f func(*Response, *Request)) {
	rt.Handle(method, pattern, HandlerFunc(f))
}

func (rt *Router) Use(m Middleware) { rt.mw = append(rt.mw, m) }

var errNoRoute = errors.New("no route")

func (rt *Router) match(r *Request) (Handler, error) {
	parts := strings.Split(strings.Trim(r.Path, "/"), "/")
	methodMismatch := false
outer:
	for _, ro := range rt.routes {
		if len(ro.segments) != len(parts) {
			continue
		}
		params := map[string]string{}
		for i, seg := range ro.segments {
			switch {
			case strings.HasPrefix(seg, ":"):
				params[seg[1:]] = parts[i]
			case seg != parts[i]:
				continue outer
			}
		}
		if ro.method != r.Method {
			methodMismatch = true
			continue
		}
		r.Params = params
		return ro.h, nil
	}
	if methodMismatch {
		return nil, fmt.Errorf("%s %s: method not allowed", r.Method, r.Path)
	}
	return nil, fmt.Errorf("%s %s: %w", r.Method, r.Path, errNoRoute)
}

func (rt *Router) Serve(w *Response, r *Request) {
	h, err := rt.match(r)
	if err != nil {
		if errors.Is(err, errNoRoute) {
			w.Status = 404
		} else {
			w.Status = 405
		}
		w.Body.WriteString(err.Error())
		return
	}
	for i := len(rt.mw) - 1; i >= 0; i-- {
		h = rt.mw[i](h)
	}
	h.Serve(w, r)
}

func logging(rt *Router) Middleware {
	return func(next Handler) Handler {
		return HandlerFunc(func(w *Response, r *Request) {
			next.Serve(w, r)
			rt.log = append(rt.log, fmt.Sprintf("%s %s -> %d (%d bytes)", r.Method, r.Path, w.Status, w.Body.Len()))
		})
	}
}

func auth(token string) Middleware {
	return func(next Handler) Handler {
		return HandlerFunc(func(w *Response, r *Request) {
			if vals := r.Header["Authorization"]; len(vals) == 0 || vals[0] != "Bearer "+token {
				w.Status = 401
				w.Body.WriteString("unauthorized")
				return
			}
			next.Serve(w, r)
		})
	}
}

type userStore struct{ users map[int]string }

func (s *userStore) Serve(w *Response, r *Request) {
	id, err := strconv.Atoi(r.Params["id"])
	if err != nil {
		w.Status = 400
		fmt.Fprintf(&w.Body, "bad id %q", r.Params["id"])
		return
	}
	name, ok := s.users[id]
	if !ok {
		w.Status = 404
		fmt.Fprintf(&w.Body, "user %d not found", id)
		return
	}
	w.Status = 200
	w.Header["Content-Type"] = "text/plain"
	fmt.Fprintf(&w.Body, "user %d: %s", id, name)
}

func main() {
	rt := &Router{}
	rt.Use(logging(rt))
	rt.Use(auth("s3cret"))
	store := &userStore{users: map[int]string{1: "ada", 2: "grace"}}
	rt.Handle("GET", "/users/:id", store)
	rt.HandleFunc("POST", "/users/:id/rename/:name", func(w *Response, r *Request) {
		id, _ := strconv.Atoi(r.Params["id"])
		old := store.users[id]
		store.users[id] = r.Params["name"]
		w.Status = 201
		fmt.Fprintf(&w.Body, "renamed %s to %s", old, r.Params["name"])
	})
	authed := map[string][]string{"Authorization": {"Bearer s3cret"}}
	reqs := []*Request{
		{Method: "GET", Path: "/users/1", Header: authed},
		{Method: "GET", Path: "/users/abc", Header: authed},
		{Method: "GET", Path: "/users/9", Header: authed},
		{Method: "POST", Path: "/users/2/rename/hopper", Header: authed},
		{Method: "GET", Path: "/users/2", Header: authed},
		{Method: "GET", Path: "/users/1"},
		{Method: "DELETE", Path: "/users/1", Header: authed},
		{Method: "GET", Path: "/nope", Header: authed},
	}
	for _, r := range reqs {
		w := &Response{Header: map[string]string{}}
		rt.Serve(w, r)
		keys := make([]string, 0, len(r.Params))
		for k := range r.Params {
			keys = append(keys, k+"="+r.Params[k])
		}
		sort.Strings(keys)
		fmt.Printf("%-6s %-24s %d %-28q %v %v\n", r.Method, r.Path, w.Status, w.Body.String(), keys, w.Header)
	}
	fmt.Println(strings.Join(rt.log, "\n"))
}
