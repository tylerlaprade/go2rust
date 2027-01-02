package main

import (
	"bytes"
	"fmt"
	"reflect"
	"runtime"
	"slices"
	"strings"
	"sync"
	"time"
)

type finder interface {
	MethodByName(string) (reflect.Method, bool)
}

type box[T any] struct{ v T }

func (b *box[T]) Get() T { return b.v }

func where() {
	pc := make([]uintptr, 20)
	fr := runtime.CallersFrames(pc[:runtime.Callers(2, pc)])
	for {
		f, more := fr.Next()
		fmt.Println(f.Function, f.File[strings.LastIndex(f.File, "/")+1:], f.Line)
		if !more || f.Function == "main.main" {
			return
		}
	}
}

func main() {
	var f finder = reflect.TypeFor[*bytes.Buffer]()
	m, ok := f.MethodByName("Truncate")
	fmt.Println(m.Name, ok)
	b := any(&box[time.Duration]{time.Second})
	d := b.(interface{ Get() time.Duration }).Get()
	fmt.Println(d)
	strings.Map(func(r rune) rune { where(); return r }, "x")
	slices.SortFunc([]int{2, 1}, func(a, b int) int { where(); return a - b })
	var o sync.Once
	o.Do(where)
	defer func() {
		fmt.Println(recover())
		where()
	}()
	bytes.NewBufferString("a").Truncate(5)
}
