package index

import (
	"sort"

	"example.com/otherpkgkeysgo/geo"
)

// Visits counts how often each point is reached: the map of this package
// is keyed by a struct the geo package declares.
type Visits struct {
	counts map[geo.Point]int
	order  []geo.Point
}

func New() *Visits { return &Visits{counts: map[geo.Point]int{}} }

func (v *Visits) Add(p geo.Point) int {
	if _, ok := v.counts[p]; !ok {
		v.order = append(v.order, p)
	}
	v.counts[p]++
	return v.counts[p]
}

func (v *Visits) Count(p geo.Point) int { return v.counts[p] }

func (v *Visits) Busiest() []geo.Point {
	pts := append([]geo.Point(nil), v.order...)
	sort.SliceStable(pts, func(i, j int) bool { return v.counts[pts[i]] > v.counts[pts[j]] })
	return pts
}

var Owners = map[geo.Tile]string{
	{At: geo.Point{X: 0, Y: 0}, Layer: 1}: "origin",
}
