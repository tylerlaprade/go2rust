package main

import (
	"fmt"
	"math"
	"time"
)

type Vec struct{ X, Y, Z float64 }

func (v Vec) Add(w Vec) Vec            { return Vec{v.X + w.X, v.Y + w.Y, v.Z + w.Z} }
func (v Vec) Sub(w Vec) Vec            { return Vec{v.X - w.X, v.Y - w.Y, v.Z - w.Z} }
func (v Vec) Scale(k float64) Vec      { return Vec{v.X * k, v.Y * k, v.Z * k} }
func (v Vec) Dot(w Vec) float64        { return v.X*w.X + v.Y*w.Y + v.Z*w.Z }
func (v Vec) Unit() Vec                { return v.Scale(1 / math.Sqrt(v.Dot(v))) }
func (v Vec) Reflect(n Vec) Vec        { return v.Sub(n.Scale(2 * v.Dot(n))) }
func (v Vec) Mix(w Vec, t float64) Vec { return v.Scale(1 - t).Add(w.Scale(t)) }

type Ray struct{ From, Along Vec }

func (r Ray) At(t float64) Vec { return r.From.Add(r.Along.Scale(t)) }

type Sphere struct {
	Center Vec
	Radius float64
	Color  Vec
	Shine  float64
}

func (s *Sphere) Hit(r Ray) (float64, bool) {
	o := r.From.Sub(s.Center)
	b := o.Dot(r.Along)
	c := o.Dot(o) - s.Radius*s.Radius
	d := b*b - c
	if d < 0 {
		return 0, false
	}
	t := -b - math.Sqrt(d)
	return t, t > 1e-4
}

var sun = Vec{1, 2, -1}.Unit()

func trace(scene []Sphere, r Ray, depth int) Vec {
	nearest, best := math.Inf(1), -1
	for i := range scene {
		if t, ok := scene[i].Hit(r); ok && t < nearest {
			nearest, best = t, i
		}
	}
	if best < 0 || depth == 0 {
		return Vec{1, 1, 1}.Mix(Vec{0.5, 0.7, 1}, 0.5*(r.Along.Y+1))
	}
	s := &scene[best]
	p := r.At(nearest)
	n := p.Sub(s.Center).Unit()
	light := math.Max(0, n.Dot(sun))
	seen := trace(scene, Ray{p, r.Along.Reflect(n)}, depth-1)
	return s.Color.Scale(0.2+0.8*light).Mix(seen, s.Shine)
}

func render(scene []Sphere, size int) (Vec, []Vec) {
	total, pixels := Vec{}, make([]Vec, 0, size*size)
	for y := range size {
		for x := range size {
			along := Vec{float64(x)/float64(size) - 0.5, 0.5 - float64(y)/float64(size), 1}.Unit()
			c := trace(scene, Ray{Vec{0, 0, -3}, along}, 4)
			total = total.Add(c.Scale(1 / float64(size)))
			pixels = append(pixels, c)
		}
	}
	return total, pixels
}

func main() {
	scene := []Sphere{
		{Vec{0, 0, 1}, 1, Vec{0.9, 0.2, 0.2}, 0.3},
		{Vec{1.3, 0.4, 0.2}, 0.5, Vec{0.2, 0.8, 0.3}, 0.5},
		{Vec{-1.1, -0.3, 0.1}, 0.6, Vec{0.2, 0.3, 0.9}, 0.6},
		{Vec{0, -101, 1}, 100, Vec{0.6, 0.6, 0.6}, 0.1},
	}
	best := time.Hour
	var total Vec
	var pixels []Vec
	for range 15 {
		start := time.Now()
		total, pixels = render(scene, 500)
		best = min(best, time.Since(start))
	}
	hash := uint64(14695981039346656037)
	for _, p := range pixels {
		for _, f := range []float64{p.X, p.Y, p.Z} {
			hash = (hash ^ math.Float64bits(f)) * 1099511628211
		}
	}
	fmt.Println(total, hash)
	for i := 0; i < len(pixels); i += 499 {
		fmt.Println(i, math.Float64bits(pixels[i].X), math.Float64bits(pixels[i].Y), math.Float64bits(pixels[i].Z))
	}
	println(best.Microseconds())
}
