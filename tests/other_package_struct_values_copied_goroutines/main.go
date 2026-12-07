package main

import (
	"fmt"
	"sync"

	"example.com/otherpkgstructsgo/geo"
)

type Sq struct{ S float64 }

func (s Sq) Area() float64 { return s.S * s.S }

func main() {
	r := geo.Rect{W: 3, H: 5, Tags: []string{"a"}}
	r2 := r
	r2.W = 9
	r2.Tags[0] = "shared"
	var wg sync.WaitGroup
	wg.Add(1)
	go func() {
		defer wg.Done()
		r.Scale(2)
		geo.Grow(&r)
	}()
	wg.Wait()
	p := &r
	p.H = 1
	done := make(chan bool)
	go func() {
		r.W += 100
		done <- true
	}()
	<-done
	var s geo.Shape = r
	shapes := []geo.Shape{r, Sq{2}, r2}
	r.W = 0
	arr := [2]geo.Rect{r, r2}
	arr[0].W = 42
	fmt.Println(r.W, r.H, r2.W, r.Tags, s.Area(), shapes[0].Area(), shapes[2].Area(), arr[0].W, r.Area())
	rs := []geo.Rect{r}
	rs[0].Scale(3)
	m := map[string]geo.Rect{"k": r2}
	fmt.Println(rs[0].W, r.W, m["k"].Area(), len(shapes))
}
