package main

import (
	"context"
	"errors"
	"fmt"
	"io"
	"strings"
)

// Handler takes interfaces another package declares: func literals, method
// values, unnamed func types of the same signature and calls all agree.
type Handler func(ctx context.Context, n int) error

type Copier func(dst io.Writer, src io.Reader) (int64, error)

func run(h Handler, n int) {
	if err := h(context.Background(), n); err != nil {
		fmt.Println("err:", err)
	}
}

func runPlain(h func(context.Context, int) error) {
	fmt.Println("plain:", h(context.TODO(), 4))
}

type Stats struct{ count int }

func (s *Stats) Handler(tag string) Handler {
	return func(_ context.Context, n int) error {
		s.count += n
		if tag == "fail" {
			return errors.New("failed " + tag)
		}
		return nil
	}
}

type Server struct {
	onEvent Handler
	saved   context.Context
}

func main() {
	run(func(ctx context.Context, n int) error {
		fmt.Println("got", n, ctx.Err() == nil)
		return nil
	}, 3)
	s := &Stats{}
	run(s.Handler("x"), 2)
	run(s.Handler("fail"), 5)
	fmt.Println("count", s.count)

	var h Handler = func(ctx context.Context, n int) error { return fmt.Errorf("bad %d", n) }
	run(h, 1)
	runPlain(func(ctx context.Context, n int) error { return fmt.Errorf("plain %d", n) })
	runPlain(h)

	handlers := map[string][]Handler{}
	handlers["a"] = append(handlers["a"], h, s.Handler("y"))
	for _, f := range handlers["a"] {
		fmt.Println(f(context.Background(), 1))
	}
	fmt.Println("count", s.count)

	// A nil interface argument, and a context the handler keeps.
	nilCheck := Handler(func(ctx context.Context, n int) error {
		if ctx == nil {
			return errors.New("nil context")
		}
		return nil
	})
	fmt.Println(nilCheck(nil, 0), nilCheck(context.Background(), 0))

	srv := &Server{}
	srv.onEvent = func(ctx context.Context, n int) error {
		srv.saved = ctx
		return nil
	}
	ctx, cancel := context.WithCancel(context.Background())
	_ = srv.onEvent(ctx, 9)
	cancel()
	fmt.Println(srv.saved.Err())

	var copyAll Copier = func(dst io.Writer, src io.Reader) (int64, error) {
		return io.Copy(dst, src)
	}
	var sb strings.Builder
	n, err := copyAll(&sb, strings.NewReader("hello"))
	fmt.Println(n, err, sb.String())
}
