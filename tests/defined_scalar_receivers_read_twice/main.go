package main

import (
	"fmt"
)

type Sq float64
type Flag bool
type Count int
type Pt struct{ X, Y float64 }

func (s Sq) Norm() float64        { return float64(s*s + s) }
func (s Sq) InUnit() bool         { return s >= 0 && s <= 1 && s == s }
func (s Sq) Half() Sq             { return s / 2 * s / s }
func (f Flag) Both() bool         { return bool(f && f) }
func (f Flag) Either(g Flag) bool { return bool(f || g || f) }
func (c Count) Sq() int           { return int(c * c) }
func (c Count) Between() bool     { return c > 0 && c < 10 && c != c+1 }
func (p Pt) Dot() float64         { return p.X*p.X + p.Y*p.Y }
func (p *Pt) Scale()              { p.X = p.X * p.X; p.Y *= p.Y }
func (p Pt) Same() bool           { return p == p && p.X == p.X }

func main() {
	fmt.Println(true)
	s := Sq(0.5)
	fmt.Println(s.Norm(), s.InUnit(), s.Half(), Sq(3).InUnit())
	f := Flag(true)
	fmt.Println(f.Both(), f.Either(false), Flag(false).Both())
	c := Count(7)
	fmt.Println(c.Sq(), c.Between(), Count(12).Between())
	p := Pt{3, 4}
	fmt.Println(p.Dot(), p.Same())
	p.Scale()
	fmt.Println(p)
}
