package shapes

import "fmt"

type Square struct{ Side float64 }

func (s Square) Area() float64 { return s.Side * s.Side }
func (s Square) Label() string { return fmt.Sprintf("square(%g)", s.Side) }

type Circle struct{ R float64 }

func (c *Circle) Area() float64 { return 3 * c.R * c.R }
func (c *Circle) Label() string { return fmt.Sprintf("circle(%g)", c.R) }
func (c *Circle) Grow()         { c.R++ }
