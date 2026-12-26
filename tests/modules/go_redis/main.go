package main

import (
	"bufio"
	"context"
	"errors"
	"fmt"
	"io"
	"net"
	"strconv"
	"strings"
	"sync"
	"time"

	"github.com/redis/go-redis/v9"
)

type server struct {
	mu   sync.Mutex
	data map[string]string
}

func command(r *bufio.Reader) ([]string, error) {
	line, err := r.ReadString('\n')
	if err != nil {
		return nil, err
	}
	n, _ := strconv.Atoi(strings.TrimSpace(line[1:]))
	args := make([]string, n)
	for i := range args {
		line, err := r.ReadString('\n')
		if err != nil {
			return nil, err
		}
		size, _ := strconv.Atoi(strings.TrimSpace(line[1:]))
		b := make([]byte, size+2)
		if _, err := io.ReadFull(r, b); err != nil {
			return nil, err
		}
		args[i] = string(b[:size])
	}
	return args, nil
}

func (s *server) answer(args []string) string {
	s.mu.Lock()
	defer s.mu.Unlock()
	bulk := func(v string) string { return fmt.Sprintf("$%d\r\n%s\r\n", len(v), v) }
	switch strings.ToLower(args[0]) {
	case "ping":
		return "+PONG\r\n"
	case "set":
		s.data[args[1]] = args[2]
		return "+OK\r\n"
	case "get":
		v, ok := s.data[args[1]]
		if !ok {
			return "$-1\r\n"
		}
		return bulk(v)
	case "incr":
		n, err := strconv.Atoi(s.data[args[1]])
		if err != nil && s.data[args[1]] != "" {
			return "-ERR value is not an integer or out of range\r\n"
		}
		s.data[args[1]] = strconv.Itoa(n + 1)
		return fmt.Sprintf(":%d\r\n", n+1)
	case "hgetall":
		return "*4\r\n" + bulk("name") + bulk("ann") + bulk("age") + bulk("30")
	case "zrange":
		return "*4\r\n" + bulk("a") + bulk("1.5") + bulk("b") + bulk("2")
	}
	return "-ERR unknown command '" + args[0] + "'\r\n"
}

func (s *server) serve(c net.Conn) {
	defer c.Close()
	r := bufio.NewReader(c)
	var queued []string
	multi := false
	for {
		args, err := command(r)
		if err != nil {
			return
		}
		switch name := strings.ToLower(args[0]); {
		case name == "multi":
			multi, queued = true, nil
			io.WriteString(c, "+OK\r\n")
		case name == "exec":
			multi = false
			fmt.Fprintf(c, "*%d\r\n%s", len(queued), strings.Join(queued, ""))
		case multi:
			queued = append(queued, s.answer(args))
			io.WriteString(c, "+QUEUED\r\n")
		case name == "subscribe":
			fmt.Fprintf(c, "*3\r\n$9\r\nsubscribe\r\n$4\r\nnews\r\n:1\r\n*3\r\n$7\r\nmessage\r\n$4\r\nnews\r\n$5\r\nhello\r\n")
		default:
			io.WriteString(c, s.answer(args))
		}
	}
}

type user struct {
	Name string `redis:"name"`
	Age  int    `redis:"age"`
}

func main() {
	l, err := net.Listen("tcp", "127.0.0.1:0")
	if err != nil {
		panic(err)
	}
	s := &server{data: map[string]string{}}
	go func() {
		for {
			c, err := l.Accept()
			if err != nil {
				return
			}
			go s.serve(c)
		}
	}()
	ctx := context.Background()
	options, err := redis.ParseURL("redis://ann:pw@" + l.Addr().String() + "/0?protocol=2&max_retries=1")
	if err != nil {
		panic(err)
	}
	fmt.Println(options.Username, options.Password, options.DB, options.MaxRetries)
	options.Username, options.Password = "", ""
	c := redis.NewClient(options)
	fmt.Println(c.Ping(ctx))
	fmt.Println(c.Set(ctx, "k", "väl\r\nue", time.Minute))
	fmt.Println(c.Get(ctx, "k").Result())
	_, err = c.Get(ctx, "none").Result()
	fmt.Println(err, err == redis.Nil)
	fmt.Println(c.Incr(ctx, "n").Val(), c.Incr(ctx, "n").Val(), c.Incr(ctx, "k").Err())
	n, err := c.Get(ctx, "n").Int()
	fmt.Println(n, err)
	var u user
	fmt.Println(c.HGetAll(ctx, "u").Scan(&u), u)
	fmt.Println(c.ZRangeWithScores(ctx, "z", 0, -1).Result())
	cmds, err := c.Pipelined(ctx, func(p redis.Pipeliner) error {
		p.Set(ctx, "p", 1, 0)
		p.Incr(ctx, "p")
		p.Get(ctx, "missing")
		return nil
	})
	fmt.Println(len(cmds), err, cmds[1])
	cmds, err = c.TxPipelined(ctx, func(p redis.Pipeliner) error {
		p.Incr(ctx, "p")
		p.Incr(ctx, "p")
		return nil
	})
	fmt.Println(cmds, err)
	fmt.Println(c.Do(ctx, "nope", 1).Err())
	var wg sync.WaitGroup
	for range 50 {
		wg.Go(func() { c.Incr(ctx, "many") })
	}
	wg.Wait()
	fmt.Println(c.Get(ctx, "many").Val())
	sub := c.Subscribe(ctx, "news")
	m, err := sub.ReceiveMessage(ctx)
	fmt.Println(m, err, sub.Close())
	fmt.Println(c.Close(), errors.Is(c.Ping(ctx).Err(), redis.ErrClosed))
}
