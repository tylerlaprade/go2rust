package geo

type Rect struct {
	W, H float64
	Tags []string
}

func (r Rect) Area() float64    { return r.W * r.H }
func (r *Rect) Scale(k float64) { r.W *= k; r.H *= k }

func Grow(r *Rect) { r.W++ }

type Shape interface{ Area() float64 }
