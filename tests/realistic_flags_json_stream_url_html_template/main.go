package main

import (
	"bytes"
	"encoding/base64"
	"encoding/json"
	"errors"
	"flag"
	"fmt"
	"html/template"
	"io"
	"log"
	"net/url"
	"os"
	"sort"
	"strings"
	"unicode/utf8"
)

type Config struct {
	Name    string
	Port    int
	Verbose bool
	Tags    multi
}

type multi []string

func (m *multi) String() string     { return strings.Join(*m, ",") }
func (m *multi) Set(v string) error { *m = append(*m, v); return nil }

func parseFlags(args []string) (Config, error) {
	var c Config
	fs := flag.NewFlagSet("server", flag.ContinueOnError)
	fs.SetOutput(io.Discard)
	fs.StringVar(&c.Name, "name", "default", "server name")
	fs.IntVar(&c.Port, "port", 8080, "port")
	fs.BoolVar(&c.Verbose, "v", false, "verbose")
	fs.Var(&c.Tags, "tag", "tags")
	err := fs.Parse(args)
	if err == nil && fs.NArg() > 0 {
		err = fmt.Errorf("unexpected arguments %q", fs.Args())
	}
	return c, err
}

type Event struct {
	Kind    string          `json:"kind"`
	Payload json.RawMessage `json:"payload"`
}

type Login struct {
	User string `json:"user"`
	OK   bool   `json:"ok"`
}

type Purchase struct {
	Item  string  `json:"item"`
	Price float64 `json:"price"`
	Meta  any     `json:"meta,omitempty"`
}

const stream = `{"kind":"login","payload":{"user":"ann","ok":true}}
{"kind":"purchase","payload":{"item":"book","price":12.5,"meta":{"gift":true,"n":2}}}
{"kind":"unknown","payload":[1,2,3]}
{"kind":"purchase","payload":{"item":"pen","price":"free"}}
{"kind":"login","payload":{"user":"bob"}}`

const page = `<h1>{{.Title}}</h1>
<ul>{{range .Items}}
  <li><a href="/item?name={{.Name}}&amp;q={{.Query}}">{{.Name}}</a> {{if .Hot}}<b>hot</b>{{end}}</li>{{end}}
</ul>
<script>var user = {{.User}};</script>
<p title="{{.Note}}">{{.Note}}</p>`

type Item struct {
	Name, Query string
	Hot         bool
}

func main() {
	for _, args := range [][]string{
		{"-name", "api", "-port=9000", "-v", "-tag", "a", "-tag", "b"},
		{"-port", "notanumber"},
		{"-name", "x", "extra"},
		{"-help"},
		{},
	} {
		c, err := parseFlags(args)
		fmt.Printf("%+v err=%v help=%t\n", c, err, errors.Is(err, flag.ErrHelp))
	}

	dec := json.NewDecoder(strings.NewReader(stream))
	var errs []error
	for i := 0; ; i++ {
		var ev Event
		if err := dec.Decode(&ev); err == io.EOF {
			break
		} else if err != nil {
			errs = append(errs, err)
			break
		}
		switch ev.Kind {
		case "login":
			var l Login
			json.Unmarshal(ev.Payload, &l)
			fmt.Printf("%d login %+v\n", i, l)
		case "purchase":
			var p Purchase
			if err := json.Unmarshal(ev.Payload, &p); err != nil {
				errs = append(errs, fmt.Errorf("event %d: %w", i, err))
				continue
			}
			fmt.Printf("%d purchase %s %.2f %v %T\n", i, p.Item, p.Price, p.Meta, p.Meta)
		default:
			errs = append(errs, fmt.Errorf("event %d: unknown kind %q (%s)", i, ev.Kind, ev.Payload))
		}
	}
	joined := errors.Join(errs...)
	fmt.Println(joined)
	var ute *json.UnmarshalTypeError
	fmt.Println(errors.As(joined, &ute), ute.Field, ute.Value)

	var generic map[string]any
	json.Unmarshal([]byte(`{"a":1,"b":[true,null,"x",2.5e3],"c":{"d":{}}}`), &generic)
	keys := make([]string, 0)
	for k := range generic {
		keys = append(keys, k)
	}
	sort.Strings(keys)
	for _, k := range keys {
		fmt.Printf("%s:%v(%T) ", k, generic[k], generic[k])
	}
	fmt.Println()
	out, _ := json.Marshal(map[string]any{"html": "<a&b>", "uni": "é☺", "f": 1e21, "small": 1e-7, "int": 42, "nil": nil, "bytes": []byte("hi")})
	fmt.Println(string(out))
	var buf bytes.Buffer
	enc := json.NewEncoder(&buf)
	enc.SetEscapeHTML(false)
	enc.SetIndent("", " ")
	enc.Encode(struct {
		A string `json:"a"`
		B []int  `json:"b,omitempty"`
		C int    `json:"-"`
		D int    `json:",string"`
	}{"<x>", nil, 5, 7})
	fmt.Print(buf.String())

	u, err := url.Parse("https://user:p%40ss@example.com:8443/a%20b/c?q=go+lang&x=1&x=2#frag")
	fmt.Println(err, u.Scheme, u.User.Username(), u.Hostname(), u.Port(), u.Path, u.RawQuery, u.Fragment)
	pw, _ := u.User.Password()
	q := u.Query()
	fmt.Println(pw, q.Get("q"), q["x"], q.Encode())
	q.Set("new", "a&b=c")
	q.Del("x")
	u.RawQuery = q.Encode()
	fmt.Println(u.String())
	ref, _ := url.Parse("../d?y=2")
	fmt.Println(u.ResolveReference(ref), url.QueryEscape("a b/c?"), url.PathEscape("a b/c?"))
	_, err = url.Parse("http://[::1")
	fmt.Println(err)

	t := template.Must(template.New("p").Parse(page))
	var hb bytes.Buffer
	err = t.Execute(&hb, map[string]any{
		"Title": "Shop & <More>",
		"Items": []Item{{"tea", "green tea", true}, {"x<y", "a&b", false}},
		"User":  map[string]any{"name": "O'Brien", "admin": false},
		"Note":  `"quoted" <tag>`,
	})
	fmt.Println(err)
	fmt.Println(hb.String())

	var lb bytes.Buffer
	logger := log.New(&lb, "app: ", log.Lmsgprefix)
	logger.Printf("started %s on %d", "api", 9000)
	logger.Println("multi", "args", 3)
	log.SetOutput(&lb)
	log.SetFlags(0)
	log.Print("std logger")
	fmt.Print(lb.String())

	enc64 := base64.StdEncoding.EncodeToString([]byte("go2rust\x00\xff"))
	dec64, err := base64.URLEncoding.DecodeString("aGk_")
	fmt.Println(enc64, string(dec64), err, base64.RawStdEncoding.EncodeToString([]byte("ab")))
	fmt.Println(utf8.RuneLen('€'), os.Getpagesize() > 0)
}
