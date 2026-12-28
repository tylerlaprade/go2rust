package sums

func Of(of []int64) int64 {
	if len(of) == 0 {
		return 0
	}
	return add(&of[0], len(of))
}

func Until(of []int64, end int) int64 { return Of(of[:end]) }
