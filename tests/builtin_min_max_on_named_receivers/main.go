package main

import (
	"fmt"
	"math"
)

type Celsius float64
type Level int
type Grade uint8

func (c Celsius) Clamp(lo, hi Celsius) Celsius { return max(lo, min(c, hi)) }
func (c Celsius) Spread(o Celsius) Celsius     { return max(c, o) - min(c, o) }
func (l Level) Cap() Level                     { return min(l*2, 10, l+3) }
func (g Grade) Floor(n Grade) Grade            { return max(g-n, 0, g/2) }

type Reading struct {
	T     Celsius
	Level Level
}

func main() {
	fmt.Println(Celsius(150).Clamp(-10, 100), Celsius(-20).Clamp(-10, 100), Celsius(5).Clamp(0, 10))
	fmt.Println(Celsius(3).Spread(-4), Level(2).Cap(), Level(9).Cap(), Grade(10).Floor(3), Grade(4).Floor(1))
	rs := []Reading{{21.5, 3}, {19, 7}, {25.25, 1}}
	lo, hi := rs[0].T, rs[0].T
	top := rs[0].Level
	for _, r := range rs[1:] {
		lo, hi = min(lo, r.T), max(hi, r.T)
		top = max(top, r.Level, Level(len(rs)))
	}
	fmt.Println(lo, hi, top, max(Celsius(math.NaN()), 1), min(Celsius(-0.0), 0))
	c := Celsius(7)
	fmt.Println(min(c, c*2, c-10), max(-c, c/2))
}
