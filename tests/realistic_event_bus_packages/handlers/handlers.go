// Package handlers has handlers that know nothing of events.
package handlers

import (
	"errors"
	"fmt"
	"sort"
)

type Logger struct {
	Prefix string
	Lines  []string
}

func (l *Logger) Logf(format string, args ...any) {
	l.Lines = append(l.Lines, l.Prefix+fmt.Sprintf(format, args...))
}

type Counter struct {
	Logger
	Counts map[string]int
}

func NewCounter() *Counter {
	return &Counter{Logger: Logger{Prefix: "[count] "}, Counts: map[string]int{}}
}

func (c *Counter) Name() string { return "counter" }

func (c *Counter) Handle(topic string, data map[string]int) error {
	keys := make([]string, 0, len(data))
	for k := range data {
		keys = append(keys, k)
	}
	sort.Strings(keys)
	for _, k := range keys {
		c.Counts[k] += data[k]
	}
	c.Logf("%s %v", topic, keys)
	return nil
}

var ErrTooBig = errors.New("too big")

type Limiter struct {
	Max  int
	Seen int
}

func (l *Limiter) Name() string { return fmt.Sprintf("limiter(%d)", l.Max) }

func (l *Limiter) Handle(topic string, data map[string]int) error {
	l.Seen++
	total := 0
	for _, v := range data {
		total += v
	}
	if total > l.Max {
		return fmt.Errorf("%s total %d: %w", topic, total, ErrTooBig)
	}
	return nil
}

type Func func(topic string, data map[string]int) error

func (f Func) Handle(topic string, data map[string]int) error { return f(topic, data) }
func (f Func) Name() string                                   { return "func" }
