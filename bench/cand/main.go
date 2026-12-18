package main

import (
	"fmt"
	"sort"
	"strings"
	"time"
)

type point struct{ x, y, z int }

func (p *point) sum() int { return p.x + p.y + p.z }

type shape interface{ area() int }

func (p point) area() int { return p.x * p.y }

var sink int
var text string
var held shape

func bench(name string, n int, f func(n int)) {
	best := time.Duration(1 << 62)
	for i := 0; i < 3; i++ {
		t := time.Now()
		f(n)
		best = min(best, time.Since(t))
	}
	fmt.Printf("%-28s %12.1f\n", name, float64(best.Nanoseconds())/float64(n))
}

func main() {
	a, b, c, d := strings.Repeat("a", 12), strings.Repeat("b", 12), strings.Repeat("c", 12), strings.Repeat("d", 12)
	bench("concat_two", 3000000, func(n int) {
		for i := 0; i < n; i++ {
			text = a + b
		}
	})
	bench("concat_four", 3000000, func(n int) {
		for i := 0; i < n; i++ {
			text = a + b + c + d
		}
	})
	for _, size := range []int{16, 256, 4096} {
		src, dst := make([]byte, size), make([]byte, size)
		bench(fmt.Sprintf("copy_%d_bytes", size), 2000000, func(n int) {
			for i := 0; i < n; i++ {
				sink += copy(dst, src)
			}
		})
	}
	bench("append_int", 10000000, func(n int) {
		var s []int
		for i := 0; i < n; i++ {
			s = append(s, i)
		}
		sink += len(s)
	})
	bench("map_int_build", 2000000, func(n int) {
		m := map[int]int{}
		for i := 0; i < n; i++ {
			m[i] = i
		}
		sink += len(m)
	})
	big := map[int]int{}
	for i := 0; i < 2000000; i++ {
		big[i] = i
	}
	bench("alloc_beside_big_int_map", 5000000, func(n int) {
		for i := 0; i < n; i++ {
			held = point{i, i, i}
		}
	})
	sink += len(big)
	big = nil
	bench("map_pop_keeping_first", 20000, func(n int) {
		m := map[int]int{}
		for i := 0; i < n; i++ {
			m[i] = i
		}
		for len(m) > 1 {
			for k := range m {
				if k != 0 {
					delete(m, k)
					break
				}
			}
		}
	})
	keys := make([]string, 1000)
	names := map[string]int{}
	for i := range keys {
		keys[i] = fmt.Sprintf("key-number-%d", i)
		names[keys[i]] = i
	}
	bench("map_string_get", 10000000, func(n int) {
		for i := 0; i < n; i++ {
			sink += names[keys[i%1000]]
		}
	})
	bench("pointer_method_on_local", 10000000, func(n int) {
		for i := 0; i < n; i++ {
			p := point{i, i, i}
			sink += p.sum()
		}
	})
	bench("box_struct", 5000000, func(n int) {
		for i := 0; i < n; i++ {
			held = point{i, i, i}
			sink += held.area()
		}
	})
	bench("builder_write_byte", 10000000, func(n int) {
		var sb strings.Builder
		for i := 0; i < n; i++ {
			sb.WriteByte('x')
		}
		sink += sb.Len()
	})
	bench("sort_ints", 1000000, func(n int) {
		s := make([]int, n)
		x := uint32(1)
		for i := range s {
			x = x*1664525 + 1013904223
			s[i] = int(x)
		}
		sort.Ints(s)
	})
	bench("unbuffered_channel", 300000, func(n int) {
		ch := make(chan int)
		go func() {
			for i := 0; i < n; i++ {
				ch <- i
			}
			close(ch)
		}()
		for v := range ch {
			sink += v
		}
	})
}
