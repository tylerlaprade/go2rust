package inner

type Shape struct {
	Width, Height int
}

func Area(s Shape) int {
	return s.Width * s.Height
}
