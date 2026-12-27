package main

import (
	"bytes"
	"crypto/tls"
	"fmt"
	"io"
	"net"
	"net/http"
	"net/http/httptest"
	"strings"
	"sync"

	"golang.org/x/net/http2"
	"golang.org/x/net/http2/h2c"
	"golang.org/x/net/http2/hpack"
	"golang.org/x/net/idna"
	"golang.org/x/net/publicsuffix"
	"golang.org/x/net/websocket"
)

func main() {
	mux := http.NewServeMux()
	mux.HandleFunc("/echo", func(w http.ResponseWriter, r *http.Request) {
		b, _ := io.ReadAll(r.Body)
		w.Header().Set("Trailer", "X-Sum")
		fmt.Fprintf(w, "%s %s %d", r.Proto, r.Method, len(b))
		w.Header().Set("X-Sum", "done")
	})
	mux.HandleFunc("/big", func(w http.ResponseWriter, r *http.Request) { io.WriteString(w, strings.Repeat("0123456789", 50000)) })
	mux.HandleFunc("/panic", func(w http.ResponseWriter, r *http.Request) { panic(http.ErrAbortHandler) })
	s := httptest.NewUnstartedServer(mux)
	if err := http2.ConfigureServer(s.Config, &http2.Server{MaxConcurrentStreams: 10}); err != nil {
		panic(err)
	}
	s.TLS = s.Config.TLSConfig
	s.StartTLS()
	defer s.Close()
	secure := &http.Client{Transport: &http2.Transport{TLSClientConfig: &tls.Config{InsecureSkipVerify: true}}}
	plain := httptest.NewServer(h2c.NewHandler(mux, &http2.Server{}))
	defer plain.Close()
	clear := &http.Client{Transport: &http2.Transport{AllowHTTP: true, DialTLS: func(network, addr string, _ *tls.Config) (net.Conn, error) { return net.Dial(network, addr) }}}
	for _, c := range []struct {
		client *http.Client
		url    string
	}{{secure, s.URL}, {clear, plain.URL}} {
		r, err := c.client.Post(c.url+"/echo", "text/plain", strings.NewReader(strings.Repeat("x", 100000)))
		if err != nil {
			panic(err)
		}
		b, err := io.ReadAll(r.Body)
		fmt.Println(r.Status, r.Proto, string(b), err, r.Trailer)
		var wg sync.WaitGroup
		sizes := make([]int, 20)
		for i := range sizes {
			wg.Go(func() {
				r, err := c.client.Get(c.url + "/big")
				if err != nil {
					panic(err)
				}
				defer r.Body.Close()
				b, _ := io.ReadAll(r.Body)
				sizes[i] = len(b)
			})
		}
		wg.Wait()
		fmt.Println(sizes)
		_, err = c.client.Get(c.url + "/panic")
		fmt.Println(strings.Contains(err.Error(), "INTERNAL_ERROR"))
	}

	var block bytes.Buffer
	e := hpack.NewEncoder(&block)
	for range 2 {
		e.WriteField(hpack.HeaderField{Name: ":method", Value: "GET"})
		e.WriteField(hpack.HeaderField{Name: "user-agent", Value: "gopher"})
	}
	fmt.Printf("%x\n", block.Bytes())
	fields, err := hpack.NewDecoder(4096, nil).DecodeFull(block.Bytes())
	fmt.Println(fields, err)
	var frames bytes.Buffer
	f := http2.NewFramer(&frames, &frames)
	f.WriteSettings(http2.Setting{ID: http2.SettingInitialWindowSize, Val: 9})
	f.WriteGoAway(3, http2.ErrCodeProtocol, []byte("why"))
	for {
		frame, err := f.ReadFrame()
		if err != nil {
			fmt.Println(err)
			break
		}
		fmt.Println(frame)
	}
	for _, name := range []string{"bücher.example", "日本語.jp", "a..b", "xn--bcher-kva.example"} {
		a, err := idna.Lookup.ToASCII(name)
		u, _ := idna.ToUnicode(name)
		fmt.Println(a, u, err)
	}
	fmt.Println(publicsuffix.EffectiveTLDPlusOne("www.shop.example.co.uk"))

	ws := httptest.NewServer(websocket.Handler(func(c *websocket.Conn) { io.Copy(c, c) }))
	defer ws.Close()
	conn, err := websocket.Dial("ws"+strings.TrimPrefix(ws.URL, "http"), "", "http://localhost/")
	if err != nil {
		panic(err)
	}
	websocket.Message.Send(conn, "over a socket")
	var back string
	fmt.Println(websocket.Message.Receive(conn, &back), back)
}
