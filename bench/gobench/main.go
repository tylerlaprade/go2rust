package main

import (
	"fmt"
	"time"
)

var sink int

func best(name string, n int, f func()) {
	ns := 1e18
	for i := 0; i < 3; i++ {
		t := time.Now()
		f()
		ns = min(ns, float64(time.Since(t).Nanoseconds())/float64(n))
	}
	fmt.Printf("%-34s %10.1f\n", name, ns)
}

func main() {
	const build = 2000000
	best("gc     int build", build, func() {
		m := map[int]int{}
		for i := 0; i < build; i++ {
			m[i] = i
		}
		sink += len(m)
	})
	const n, gets = 100000, 10000000
	m := map[int]int{}
	for i := 0; i < n; i++ {
		m[i] = i
	}
	best("gc     int get", gets, func() {
		k := 0
		for i := 0; i < gets; i++ {
			k = (k + 7919) % n
			sink += m[k]
		}
	})
	keys := make([]string, 1000)
	names := map[string]int{}
	for i := range keys {
		keys[i] = fmt.Sprintf("key-number-%d", i)
		names[keys[i]] = i
	}
	best("gc     string get", gets, func() {
		for i := 0; i < gets; i++ {
			sink += names[keys[i%1000]]
		}
	})
	const ranges = 200
	best("gc     range 100k (per entry)", ranges*n, func() {
		for r := 0; r < ranges; r++ {
			for _, v := range m {
				sink += v
			}
		}
	})
	for _, c := range []struct {
		label string
		n     int
		keep  bool
	}{{"pop front 200k", 200000, false}, {"pop keeping first 20k", 20000, true}} {
		best("gc     "+c.label, c.n, func() {
			m := map[int]int{}
			for i := 0; i < c.n; i++ {
				m[i] = i
			}
			floor := 0
			if c.keep {
				floor = 1
			}
			for len(m) > floor {
				for k := range m {
					if !(c.keep && k == 0) {
						delete(m, k)
						break
					}
				}
			}
		})
	}
	const churn = 5000000
	best("gc     set+delete", churn, func() {
		for d := 0; d < churn; d++ {
			m[1000000+d] = d
			delete(m, 1000000+d)
		}
	})
}
