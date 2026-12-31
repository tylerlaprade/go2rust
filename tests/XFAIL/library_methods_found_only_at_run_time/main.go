package main

import (
	"bufio"
	"bytes"
	"container/heap"
	"encoding"
	"encoding/gob"
	"encoding/json"
	"encoding/xml"
	"errors"
	"expvar"
	"flag"
	"fmt"
	"html/template"
	"io"
	"io/fs"
	"iter"
	"log/slog"
	"math/big"
	"net/netip"
	"net/url"
	"os"
	"reflect"
	"regexp"
	"slices"
	"strings"
	"testing/fstest"
	"text/tabwriter"
	"time"
)

type Named interface{ Hostname() string }

type wrapped struct {
	*url.URL
	*bufio.ReadWriter
}

type ih []int

func (h ih) Len() int           { return len(h) }
func (h ih) Less(i, j int) bool { return h[i] < h[j] }
func (h ih) Swap(i, j int)      { h[i], h[j] = h[j], h[i] }
func (h *ih) Push(x any)        { *h = append(*h, x.(int)) }
func (h *ih) Pop() any          { o := *h; v := o[len(o)-1]; *h = o[:len(o)-1]; return v }

type sl = slog.Level

type level struct{ sl }

func use[T interface{ Seq() iter.Seq[int] }](t T) (n int) {
	for v := range t.Seq() {
		n += v
	}
	return
}

type s3 struct{}

func (s3) Seq() iter.Seq[int] { return slices.Values([]int{1, 2, 3}) }

func main() {
	u, _ := url.Parse("https://a.b:80/x?q=1")
	var x any = u
	if n, ok := x.(Named); ok {
		fmt.Println(n.Hostname())
	}
	if n, ok := x.(interface{ Port() string }); ok {
		fmt.Println(n.Port())
	}
	x = netip.MustParseAddr("1.2.3.4")
	if m, ok := x.(encoding.BinaryMarshaler); ok {
		b, _ := m.MarshalBinary()
		fmt.Println(b)
	}
	_, ok := reflect.TypeOf(x).MethodByName("Is4In6")
	fmt.Println(ok, reflect.TypeFor[big.Int]().NumMethod(), reflect.TypeFor[*big.Int]().NumMethod())
	w := wrapped{u, nil}
	fmt.Println(reflect.TypeOf(w).NumMethod(), w.Query())
	st := reflect.StructOf([]reflect.StructField{{Name: "Time", Type: reflect.TypeFor[time.Time](), Anonymous: true}})
	fmt.Println(st, st.NumMethod())
	h := &ih{3, 1, 2}
	heap.Init(h)
	fmt.Println(heap.Pop(h))
	template.Must(template.New("t").Parse("{{.Host}} {{.Port}} {{.JoinPath \"y\"}} {{len .Query}} <{{.}}>\n")).Execute(os.Stdout, u)
	var buf bytes.Buffer
	gob.Register(time.Time{})
	gob.NewEncoder(&buf).Encode(struct{ A any }{time.Unix(5, 0).UTC()})
	var back struct{ A any }
	fmt.Println(gob.NewDecoder(&buf).Decode(&back), back.A)
	j, err := json.Marshal(map[any]int{})
	fmt.Println(string(j), err)
	j, _ = json.Marshal(map[netip.Addr]any{netip.MustParseAddr("::1"): big.NewInt(9)})
	fmt.Println(string(j))
	var v struct {
		XMLName xml.Name
		T       time.Time `xml:"t,attr"`
		L       level     `xml:"l"`
	}
	fmt.Println(xml.Unmarshal([]byte(`<a t="2020-01-02T03:04:05Z"><l>WARN</l></a>`), &v), v.T, v.L)
	fsys := fstest.MapFS{"a/b.txt": {Data: []byte("hi")}}
	fs.WalkDir(fsys, ".", func(p string, d fs.DirEntry, err error) error { fmt.Println(p, d, err); return nil })
	fmt.Println(fstest.TestFS(fsys, "a/b.txt"))
	expvar.NewInt("n").Add(3)
	expvar.Do(func(kv expvar.KeyValue) {
		if kv.Key == "n" {
			fmt.Println(kv.Value)
		}
	})
	fl := flag.NewFlagSet("f", flag.ContinueOnError)
	fl.TextVar(&v.T, "when", time.Time{}, "when `it` is")
	fl.SetOutput(os.Stdout)
	fmt.Println(fl.Parse([]string{"-when", "bad"}))
	slog.New(slog.NewTextHandler(os.Stdout, &slog.HandlerOptions{Level: level{slog.LevelDebug}, ReplaceAttr: func(g []string, a slog.Attr) slog.Attr {
		if a.Key == "time" {
			return slog.Attr{}
		}
		return a
	}})).Debug("m", "u", u, "e", errors.Join(io.EOF, fs.ErrExist))
	tw := tabwriter.NewWriter(os.Stdout, 0, 8, 1, '.', tabwriter.Debug)
	fmt.Fprintf(tw, "a\tb\nccc\td\n")
	tw.Flush()
	fmt.Println(regexp.MustCompile(`(\w)(\d+)`).ReplaceAllString("a12 b3", "$2$1"), use(s3{}))
	var we io.WriterTo = strings.NewReader("tail\n")
	we.WriteTo(os.Stdout)
	f, err := os.Open("nonexistent")
	fmt.Println(f, errors.Is(err, fs.ErrNotExist))
}
