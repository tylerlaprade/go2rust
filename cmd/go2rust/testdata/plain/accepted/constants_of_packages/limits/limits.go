package limits

const (
	Rows    = 6
	Columns = Rows * 2
	Mark    = '#'
	Code    = 3
)

const Small uint8 = 1 << 3

func Cells() int { return Rows * Columns }
