// A struct appended to a slice of one of the program's interfaces goes in
// as a copy, from a variable, a range variable, an element, or a field of
// an element. Writing the place it came from afterwards leaves the
// interface's value alone.
package main

import (
	"fmt"
	"sync"
)

type Base struct{ ID int }

func (b Base) Describe() string { return fmt.Sprintf("base#%d", b.ID) }

func (b *Base) Bump() { b.ID++ }

type Unit struct {
	Base
	Name string
}

type Describer interface{ Describe() string }

func main() {
	us := []Unit{{Base{1}, "a"}}
	u := Unit{Base{2}, "b"}
	var ds []Describer
	ds = append(ds, us[0].Base)
	ds = append(ds, us[0])
	ds = append(ds, u)
	ds = append(ds, u.Base)
	for _, r := range us {
		ds = append(ds, r)
	}
	holder := &struct{ Units []Unit }{us}
	ds = append(ds, holder.Units[0].Base)
	ds = append(ds, holder.Units[0])
	for _, r := range holder.Units {
		ds = append(ds, r, r.Base)
	}
	us[0].ID = 5
	us[0].Bump()
	u.ID = 6
	for _, d := range ds {
		fmt.Print(d.Describe(), " ")
	}
	fmt.Println()
	fmt.Println(us[0].Describe(), u.Describe())

	// Workers append copies of shared units under a lock and then change
	// the units; the copies keep the values they were taken with.
	var wg sync.WaitGroup
	var mu sync.Mutex
	var got []Describer
	units := []Unit{{Base{10}, "x"}, {Base{20}, "y"}}
	for i := range units {
		wg.Add(1)
		go func() {
			defer wg.Done()
			mu.Lock()
			defer mu.Unlock()
			got = append(got, units[i])
			units[i].Bump()
		}()
	}
	wg.Wait()
	total := 0
	for _, d := range got {
		var id int
		fmt.Sscanf(d.Describe(), "base#%d", &id)
		total += id
	}
	fmt.Println(len(got), total, units[0].ID+units[1].ID)
}
