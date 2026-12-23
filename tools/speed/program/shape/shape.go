package shape

type Counter struct {
	total int
	calls int
}

func (c *Counter) Add(n int) {
	c.total = c.total*31 + n
	c.calls++
}

func (c *Counter) Total() int { return c.total + c.calls }

type Grid struct {
	cells []int
	width int
}

func NewGrid(width, height int) *Grid {
	return &Grid{cells: make([]int, width*height), width: width}
}

func (g *Grid) At(x, y int) int { return g.cells[y*g.width+x] }

func (g *Grid) Set(x, y, v int) { g.cells[y*g.width+x] = v }

func (g *Grid) Near(x, y int) int {
	sum := g.At(x, y)
	if x > 0 {
		sum += g.At(x-1, y)
	}
	if x+1 < g.width {
		sum += g.At(x+1, y)
	}
	return sum
}
