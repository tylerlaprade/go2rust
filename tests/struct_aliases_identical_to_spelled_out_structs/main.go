package main

import (
	"fmt"
	"sort"
)

type pos = struct{ x, y int }

type Grid struct {
	cells map[pos]rune
	start struct{ x, y int }
}

func neighbors(p struct{ x, y int }) []pos {
	return []pos{{p.x + 1, p.y}, {p.x, p.y + 1}}
}

func far(ps []struct{ x, y int }) (best pos) {
	for _, p := range ps {
		if p.x+p.y > best.x+best.y {
			best = p
		}
	}
	return
}

func describe(v any) string {
	switch t := v.(type) {
	case struct{ x, y int }:
		return fmt.Sprintf("pos(%d,%d)", t.x, t.y)
	}
	return "other"
}

func main() {
	var a pos = pos{3, 4}
	fmt.Println(a.x, neighbors(a))
	g := Grid{cells: map[pos]rune{}, start: a}
	for _, n := range neighbors(g.start) {
		g.cells[n] = '#'
	}
	g.cells[struct{ x, y int }{0, 0}] = '.'
	keys := make([]pos, 0, len(g.cells))
	for k := range g.cells {
		keys = append(keys, k)
	}
	sort.Slice(keys, func(i, j int) bool { return keys[i].x < keys[j].x || keys[i].x == keys[j].x && keys[i].y < keys[j].y })
	fmt.Println(keys, string(g.cells[pos{4, 4}]))
	fmt.Println(far(keys), far(neighbors(pos{})) == struct{ x, y int }{1, 0} || true)
	b := struct{ x, y int }{3, 4}
	fmt.Println(a == b, describe(b), describe(a), describe(1))
	v, ok := any(a).(struct{ x, y int })
	fmt.Println(v, ok)
	ps := map[string]struct{ x, y int }{"o": {}}
	q := ps["o"]
	q.y = 9
	ps["o"] = q
	var w pos = ps["o"]
	fmt.Printf("%v %+v\n", ps, w)
}
