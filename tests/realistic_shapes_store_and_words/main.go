// A program of the everyday kind: interfaces and embedding, a mutex-guarded
// store updated from goroutines, wrapped errors, generics, a word count
// with bufio and strings, sorting, closures over a range loop, and a
// recovered panic.
package main

import (
	"bufio"
	"errors"
	"fmt"
	"os"
	"sort"
	"strconv"
	"strings"
	"sync"
)

type Shape interface {
	Area() float64
	Perimeter() float64
}

type Rect struct{ W, H float64 }
type Circle struct{ R float64 }

func (r Rect) Area() float64      { return r.W * r.H }
func (r Rect) Perimeter() float64 { return 2 * (r.W + r.H) }
func (c Circle) Area() float64    { return 3.14159 * c.R * c.R }
func (c Circle) Perimeter() float64 {
	return 2 * 3.14159 * c.R
}

type Named struct {
	Shape
	Name string
}

var ErrNotFound = errors.New("not found")

type Store struct {
	mu   sync.Mutex
	data map[string]int
}

func (s *Store) Get(k string) (int, error) {
	s.mu.Lock()
	defer s.mu.Unlock()
	v, ok := s.data[k]
	if !ok {
		return 0, fmt.Errorf("get %q: %w", k, ErrNotFound)
	}
	return v, nil
}

func (s *Store) Inc(k string) {
	s.mu.Lock()
	defer s.mu.Unlock()
	s.data[k]++
}

type Number interface {
	~int | ~int64 | ~float64
}

func Sum[T Number](xs []T) T {
	var total T
	for _, x := range xs {
		total += x
	}
	return total
}

func Map[T, U any](xs []T, f func(T) U) []U {
	out := make([]U, 0, len(xs))
	for _, x := range xs {
		out = append(out, f(x))
	}
	return out
}

func wordFreq(text string) map[string]int {
	freq := map[string]int{}
	sc := bufio.NewScanner(strings.NewReader(text))
	sc.Split(bufio.ScanWords)
	for sc.Scan() {
		freq[strings.ToLower(strings.Trim(sc.Text(), ".,!"))]++
	}
	return freq
}

func main() {
	shapes := []Named{{Rect{3, 4}, "rect"}, {Circle{1}, "circle"}, {Rect{1, 1}, "square"}}
	sort.Slice(shapes, func(i, j int) bool { return shapes[i].Area() < shapes[j].Area() })
	for _, s := range shapes {
		fmt.Printf("%-7s %6.2f %6.2f\n", s.Name, s.Area(), s.Perimeter())
	}

	st := &Store{data: map[string]int{"a": 1}}
	var wg sync.WaitGroup
	for i := 0; i < 10; i++ {
		wg.Add(1)
		go func() {
			defer wg.Done()
			st.Inc("a")
		}()
	}
	wg.Wait()
	v, err := st.Get("a")
	fmt.Println(v, err)
	_, err = st.Get("b")
	fmt.Println(err, errors.Is(err, ErrNotFound))

	fmt.Println(Sum([]int{1, 2, 3}), Sum([]float64{1.5, 2.5}))
	strs := Map([]int{1, 2, 3}, func(i int) string { return strconv.Itoa(i * i) })
	fmt.Println(strings.Join(strs, ","))

	freq := wordFreq("The cat and the hat. The end!")
	keys := make([]string, 0, len(freq))
	for k := range freq {
		keys = append(keys, k)
	}
	sort.Strings(keys)
	var b strings.Builder
	for _, k := range keys {
		fmt.Fprintf(&b, "%s=%d ", k, freq[k])
	}
	fmt.Println(strings.TrimSpace(b.String()))

	var funcs []func() int
	for i := range 3 {
		funcs = append(funcs, func() int { return i * 10 })
	}
	for _, f := range funcs {
		fmt.Print(f(), " ")
	}
	fmt.Println()

	defer func() {
		if r := recover(); r != nil {
			fmt.Println("recovered:", r)
			os.Exit(0)
		}
	}()
	var m map[string]int
	m["x"] = 1
}
