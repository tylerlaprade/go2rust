// Generic types of another package used from goroutines: a cache shared by
// workers and results sent over a channel of an instantiated type.
package main

import (
	"errors"
	"fmt"
	"sort"
	"sync"

	"example.com/generictypesgo/kit"
)

type Profile struct {
	Name  string
	Score int
}

func main() {
	cache := kit.NewCache[string, *Profile]()
	results := make(chan kit.Result[int], 8)
	var wg sync.WaitGroup
	for i := 0; i < 8; i++ {
		wg.Add(1)
		go func() {
			defer wg.Done()
			name := []string{"ann", "bob", "cy"}[i%3]
			p := cache.GetOrSet(name, func() *Profile { return &Profile{Name: name, Score: len(name) * 10} })
			if i == 5 {
				results <- kit.Result[int]{Err: errors.New("skipped")}
				return
			}
			results <- kit.Result[int]{Val: p.Score + i}
		}()
	}
	wg.Wait()
	close(results)
	vals, errs := kit.Collect(results)
	sort.Ints(vals)
	fmt.Println(vals, errs, cache.Hits(), kit.SortedKeys(cache))
}
