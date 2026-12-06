// In a program with goroutines: net/url translated from source: user info, ports, escaped paths, query
// values in sorted order, references resolved against a base, escaping,
// *url.Error and url.EscapeError through errors.As, and URLs built from
// fields. Values.Encode ranges over slices.Sorted(maps.Keys(v)) in the
// package's one file, which has a //go:linkname.
package main

import (
	"errors"
	"fmt"
	"net/url"
	"sort"
	"sync"
)

func main() {
	u, err := url.Parse("https://alice:s3cret@example.com:8443/a/b%20c/../d?x=1&y=two&x=3#frag")
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Println(u.Scheme, u.Host, u.Hostname(), u.Port())
	fmt.Println(u.Path, u.RawPath, u.EscapedPath())
	fmt.Println(u.RawQuery, u.Fragment)
	fmt.Println(u.User.Username())
	pw, ok := u.User.Password()
	fmt.Println(pw, ok)
	fmt.Println(u.String())
	fmt.Println(u.Redacted())

	q := u.Query()
	keys := make([]string, 0, len(q))
	for k := range q {
		keys = append(keys, k)
	}
	sort.Strings(keys)
	for _, k := range keys {
		fmt.Println(k, q[k], q.Get(k))
	}
	q.Set("z", "a b&c")
	q.Add("x", "5")
	q.Del("y")
	fmt.Println(q.Encode(), q.Has("y"))

	base, _ := url.Parse("http://example.com/dir/page.html")
	for _, ref := range []string{"other.html", "../up", "/root", "?q=1", "//cdn.example.org/x"} {
		r, _ := url.Parse(ref)
		fmt.Println(base.ResolveReference(r))
	}

	fmt.Println(url.QueryEscape("a b/c?d=e&f"), url.PathEscape("a b/c?d"))
	s, err := url.QueryUnescape("a%20b+c%2F")
	fmt.Println(s, err)
	_, err = url.QueryUnescape("bad%zz")
	fmt.Println(err)
	var ee url.EscapeError
	fmt.Println(errors.As(err, &ee), string(ee))

	_, err = url.Parse("http://[::1")
	fmt.Println(err)
	var ue *url.Error
	if errors.As(err, &ue) {
		fmt.Println(ue.Op, ue.URL)
	}

	vals, err := url.ParseQuery("a=1&b=2&a=3&c")
	fmt.Println(vals["a"], vals.Get("b"), vals.Has("c"), err)

	u2 := &url.URL{Scheme: "https", Host: "go.dev", Path: "/doc/a b", RawQuery: url.Values{"k": {"v 1", "v2"}}.Encode()}
	fmt.Println(u2)
	fmt.Println(u2.RequestURI(), u2.IsAbs(), u2.JoinPath("x", "../y").String())

	m, _ := url.Parse("mailto:someone@example.com")
	fmt.Println(m.Scheme, m.Opaque, m.IsAbs())
	fmt.Println(url.UserPassword("bob", "p@ss").String())

	refs := []string{"a?x=1", "/b#f", "../c?y=2&y=3"}
	resolved := make([]string, len(refs))
	var wg sync.WaitGroup
	for i, ref := range refs {
		wg.Add(1)
		go func() {
			defer wg.Done()
			r, err := url.Parse(ref)
			if err != nil {
				resolved[i] = err.Error()
				return
			}
			resolved[i] = base.ResolveReference(r).String() + " " + r.Query().Encode()
		}()
	}
	wg.Wait()
	for _, s := range resolved {
		fmt.Println(s)
	}
}
