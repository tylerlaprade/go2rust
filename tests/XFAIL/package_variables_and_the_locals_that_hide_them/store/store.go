package store

import "sync"

type Shelf struct {
	Names []string
	Size  [3]int
	Next  *Shelf
}

var (
	Default = Shelf{Names: []string{"a", "b"}, Size: [3]int{1, 2, 3}}
	Counts  = map[string]int{"first": 1}
	Grid    [2][3]int
	Hook    = func(n int) int { return n + len(Default.Names) }
	Match   = 7
	Mu      sync.Mutex
)

func Total() int { return Default.Size[0] + Default.Size[1] + Default.Size[2] + Match }
