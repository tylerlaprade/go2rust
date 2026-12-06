// In a program with goroutines: a type satisfies an interface of a package
// its own package does not import: main hands a *store.DB and a store.Fixed to api as api.Storer
// values, though neither store nor api imports the other. The *DB stays a
// pointer: api's increments reach the DB main holds.
package main

import (
	"fmt"
	"sync"

	"example.com/unrelatedgo/api"
	"example.com/unrelatedgo/store"
)

func newService(s api.Storer) *api.Service { return &api.Service{S: s} }

func main() {
	db := store.New()
	svc := &api.Service{S: db}
	svc.Incr("a")
	svc.Incr("a")
	fmt.Println(svc.Incr("a"), svc.Incr("b"))
	v, ok := db.Get("a")
	fmt.Println(v, ok, db.Len())

	var s api.Storer = store.Fixed{}
	fmt.Println(newService(s).Incr("hello"))
	s = db
	fmt.Println(newService(s).Incr("b"), db.Len())

	stores := []api.Storer{db, store.Fixed{}, s}
	fmt.Println(api.Total(stores, "a"))
	if d, ok := svc.S.(*store.DB); ok {
		fmt.Println("same DB:", d == db)
	}
	if _, ok := stores[1].(store.Fixed); ok {
		fmt.Println("fixed")
	}

	// Goroutines increment through the interface, one at a time.
	var mu sync.Mutex
	var wg sync.WaitGroup
	for i := 0; i < 4; i++ {
		wg.Add(1)
		go func() {
			defer wg.Done()
			mu.Lock()
			defer mu.Unlock()
			svc.Incr("c")
		}()
	}
	wg.Wait()
	c, _ := db.Get("c")
	fmt.Println("c", c)
}
