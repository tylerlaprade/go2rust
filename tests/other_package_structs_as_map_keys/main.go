package main

import (
	"fmt"

	"example.com/otherpkgkeys/geo"
	"example.com/otherpkgkeys/index"
)

type edge struct {
	from, to geo.Point
}

func main() {
	v := index.New()
	start := geo.Point{X: 1, Y: 1}
	v.Add(start)
	for _, n := range geo.Neighbors(start) {
		v.Add(n)
		for _, m := range geo.Neighbors(n) {
			v.Add(m)
		}
	}
	fmt.Println(v.Count(start), v.Count(geo.Point{X: 2, Y: 2}), v.Count(geo.Point{X: 9, Y: 9}))
	fmt.Println(v.Busiest()[:3])

	index.Owners[geo.Tile{At: start, Layer: 2}] = "start"
	fmt.Println(index.Owners[geo.Tile{Layer: 1}], index.Owners[geo.Tile{At: geo.Point{X: 1, Y: 1}, Layer: 2}], len(index.Owners))

	seen := map[geo.Segment]bool{}
	seen[geo.Segment{start, {X: 2, Y: 1}}] = true
	fmt.Println(seen[geo.Segment{{X: 1, Y: 1}, {X: 2, Y: 1}}], seen[geo.Segment{}])

	edges := map[edge]int{}
	edges[edge{start, geo.Point{X: 1, Y: 2}}] += 3
	edges[edge{start, geo.Point{X: 1, Y: 2}}]++
	fmt.Println(edges[edge{from: geo.Point{X: 1, Y: 1}, to: geo.Point{X: 1, Y: 2}}], len(edges))

	pairs := map[[2]geo.Point]string{{start, start}: "loop"}
	fmt.Println(pairs[[2]geo.Point{{X: 1, Y: 1}, {X: 1, Y: 1}}], fmt.Sprint(pairs))
}
