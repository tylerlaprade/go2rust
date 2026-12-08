package main

import (
	"context"
	"errors"
	"fmt"
	"sort"
	"sync"
)

// Handler takes an interface another package declares; handlers run on
// goroutines and are called through the named and the unnamed func type.
type Handler func(ctx context.Context, n int) error

type Bus struct {
	mu       sync.Mutex
	handlers []Handler
	log      []string
}

func (b *Bus) Subscribe(h Handler) { b.handlers = append(b.handlers, h) }

func (b *Bus) Publish(ctx context.Context, n int) []error {
	errs := make([]error, len(b.handlers))
	var wg sync.WaitGroup
	for i, h := range b.handlers {
		wg.Add(1)
		go func(i int, h Handler) {
			defer wg.Done()
			errs[i] = h(ctx, n)
		}(i, h)
	}
	wg.Wait()
	return errs
}

func (b *Bus) Recorder(tag string) Handler {
	return func(_ context.Context, n int) error {
		b.mu.Lock()
		defer b.mu.Unlock()
		b.log = append(b.log, fmt.Sprintf("%s:%d", tag, n))
		return nil
	}
}

func each(fs []func(context.Context, int) error, n int) int {
	failed := 0
	for _, f := range fs {
		if f(context.Background(), n) != nil {
			failed++
		}
	}
	return failed
}

func main() {
	bus := &Bus{}
	bus.Subscribe(bus.Recorder("a"))
	bus.Subscribe(bus.Recorder("b"))
	bus.Subscribe(func(ctx context.Context, n int) error {
		if n > 1 {
			return errors.New("too big")
		}
		return ctx.Err()
	})
	ctx, cancel := context.WithCancel(context.Background())
	fmt.Println(bus.Publish(ctx, 1))
	cancel()
	fmt.Println(bus.Publish(ctx, 2))
	sort.Strings(bus.log)
	fmt.Println(bus.log)

	done := make(chan Handler, 1)
	go func() {
		done <- func(ctx context.Context, n int) error { return fmt.Errorf("from goroutine %d", n) }
	}()
	h := <-done
	fmt.Println(h(context.Background(), 7))
	fmt.Println(each([]func(context.Context, int) error{h, bus.Recorder("c")}, 3))
}
