//go:build !amd64 && !arm64

package sums

func Of(of []int64) (sum int64) {
	for _, n := range of {
		sum += n
	}
	return sum
}
