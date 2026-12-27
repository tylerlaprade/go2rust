package sums

//go:noescape
func add(first *int64, count int) int64

func Of(of []int64) int64 {
	if len(of) == 0 {
		return 0
	}
	return add(&of[0], len(of))
}
