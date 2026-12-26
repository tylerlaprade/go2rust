package main

import (
	"fmt"
	"io"
	"net/http"
	"net/http/httptest"
	"strings"

	"github.com/gorilla/mux"
)

func main() {
	r := mux.NewRouter()
	r.Use(func(next http.Handler) http.Handler {
		return http.HandlerFunc(func(w http.ResponseWriter, q *http.Request) {
			name := ""
			if route := mux.CurrentRoute(q); route != nil {
				name = route.GetName()
			}
			w.Header().Set("X-Route", name)
			next.ServeHTTP(w, q)
		})
	})
	show := func(w http.ResponseWriter, q *http.Request) { fmt.Fprint(w, q.URL.Path, " ", mux.Vars(q)) }
	r.HandleFunc("/books/{id:[0-9]+}/page/{page}", show).Methods("GET", "HEAD").Name("page")
	r.HandleFunc("/search", show).Queries("q", "{q}", "n", "{n:[0-9]+}").Name("search")
	r.HandleFunc("/ajax", show).Headers("X-Requested-With", "XMLHttpRequest")
	r.Host("{sub}.example.com").Path("/home").HandlerFunc(show).Name("host")
	r.PathPrefix("/static/").Handler(http.StripPrefix("/static/", http.HandlerFunc(show)))
	api := r.PathPrefix("/api").Subrouter().StrictSlash(true)
	api.HandleFunc("/items/", show).Methods(http.MethodPost).Schemes("http")
	r.NotFoundHandler = http.HandlerFunc(func(w http.ResponseWriter, q *http.Request) { http.Error(w, "nothing at "+q.URL.Path, 404) })
	s := httptest.NewServer(r)
	defer s.Close()
	client := &http.Client{CheckRedirect: func(*http.Request, []*http.Request) error { return http.ErrUseLastResponse }}
	do := func(method, path, host string, header ...string) {
		q, _ := http.NewRequest(method, s.URL+path, nil)
		if host != "" {
			q.Host = host
		}
		for i := 0; i < len(header); i += 2 {
			q.Header.Set(header[i], header[i+1])
		}
		a, err := client.Do(q)
		if err != nil {
			panic(err)
		}
		b, _ := io.ReadAll(a.Body)
		fmt.Println(method, path, a.StatusCode, a.Header["X-Route"], a.Header["Location"], strings.TrimSpace(string(b)))
	}
	do("GET", "/books/12/page/x%2Fy", "")
	do("GET", "/books/ab/page/1", "")
	do("POST", "/books/12/page/1", "")
	do("GET", "/search?q=go&n=3", "")
	do("GET", "/search?q=go&n=x", "")
	do("GET", "/ajax", "", "X-Requested-With", "XMLHttpRequest")
	do("GET", "/ajax", "")
	do("GET", "/home", "www.example.com")
	do("GET", "/static/css/a.css", "")
	do("POST", "/api/items/", "")
	do("POST", "/api/items", "")
	do("GET", "/a//b/../c", "")
	fmt.Println(r.Get("page").URL("id", "7", "page", "two"))
	fmt.Println(r.Get("page").URL("id", "x", "page", "two"))
	fmt.Println(r.Get("host").URL("sub", "www"))
	fmt.Println(r.Get("search").URLPath())
	r.Walk(func(route *mux.Route, _ *mux.Router, above []*mux.Route) error {
		path, err := route.GetPathTemplate()
		methods, _ := route.GetMethods()
		fmt.Println(path, err, methods, len(above))
		return nil
	})
}
