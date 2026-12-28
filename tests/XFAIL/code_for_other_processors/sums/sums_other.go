//go:build !amd64 && !arm64

package sums

import "unsafe"

func add(first *int64, count int) (sum int64) {
	for _, n := range unsafe.Slice(first, count) {
		sum += n
	}
	return sum
}
