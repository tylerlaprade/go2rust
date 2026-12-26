package main

import (
	"errors"
	"fmt"
	"net/http"
	"net/http/httptest"
	"strings"
	"time"

	"github.com/gorilla/websocket"
)

type message struct {
	Text string `json:"text"`
	N    int    `json:"n"`
}

func main() {
	up := websocket.Upgrader{EnableCompression: true, Subprotocols: []string{"chat"}, CheckOrigin: func(r *http.Request) bool { return r.Header.Get("Origin") != "http://evil.example" }}
	said := make(chan string, 1)
	s := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		c, err := up.Upgrade(w, r, http.Header{"X-Hello": {"yes"}})
		if err != nil {
			fmt.Println("upgrade:", err)
			return
		}
		defer c.Close()
		c.SetReadLimit(1 << 20)
		for {
			kind, b, err := c.ReadMessage()
			if err != nil {
				said <- fmt.Sprintln("server:", err, websocket.IsCloseError(err, websocket.CloseNormalClosure))
				return
			}
			if string(b) == "json" {
				var m message
				err := c.ReadJSON(&m)
				m.N++
				said <- fmt.Sprintln("json", err, c.WriteJSON(m))
				continue
			}
			c.WriteMessage(kind, b)
		}
	}))
	defer s.Close()
	url := "ws" + strings.TrimPrefix(s.URL, "http")
	_, r, err := websocket.DefaultDialer.Dial(url, http.Header{"Origin": {"http://evil.example"}})
	fmt.Println(err, errors.Is(err, websocket.ErrBadHandshake), r.StatusCode)
	d := websocket.Dialer{EnableCompression: true, Subprotocols: []string{"other", "chat"}, HandshakeTimeout: time.Second * 10}
	c, r, err := d.Dial(url, nil)
	if err != nil {
		panic(err)
	}
	fmt.Println(c.Subprotocol(), r.Header.Get("X-Hello"), r.Header.Get("Sec-Websocket-Extensions"))
	for _, n := range []int{0, 1, 125, 126, 70000, 300000} {
		if err := c.WriteMessage(websocket.BinaryMessage, []byte(strings.Repeat("b", n))); err != nil {
			panic(err)
		}
		kind, b, err := c.ReadMessage()
		fmt.Println(kind, len(b), err)
	}
	c.WriteMessage(websocket.TextMessage, []byte("json"))
	c.WriteJSON(message{"héllo", 1})
	var m message
	fmt.Println(c.ReadJSON(&m), m)
	fmt.Print(<-said)
	w, _ := c.NextWriter(websocket.TextMessage)
	for i := range 3 {
		fmt.Fprintf(w, "part%d ", i)
	}
	fmt.Println(w.Close())
	_, b, err := c.ReadMessage()
	fmt.Println(string(b), err)
	pong := make(chan string, 1)
	c.SetPongHandler(func(s string) error { pong <- s; return nil })
	c.WriteControl(websocket.PingMessage, []byte("ping!"), time.Now().Add(time.Second*10))
	c.WriteMessage(websocket.TextMessage, []byte("after"))
	_, b, _ = c.ReadMessage()
	fmt.Println(string(b), <-pong)
	c.WriteControl(websocket.CloseMessage, websocket.FormatCloseMessage(websocket.CloseNormalClosure, "bye"), time.Now().Add(time.Second*10))
	_, _, err = c.ReadMessage()
	fmt.Println(err)
	fmt.Print(<-said)
	s.Close()
}
