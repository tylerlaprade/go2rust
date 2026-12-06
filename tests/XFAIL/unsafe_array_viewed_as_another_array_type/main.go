// A pointer to an array of integers converted through unsafe.Pointer to a
// pointer to an array of another integer type views the same memory, as
// internal/chacha8rand's block_generic views its [32]uint64 buffer as
// [16][4]uint32. Element writes through the view land in the original
// array in the machine's byte order (little-endian here).
package main

import (
	"fmt"
	"unsafe"
)

func fill(buf *[4]uint64) {
	b := (*[2][4]uint32)(unsafe.Pointer(buf))
	for i := range b[0] {
		b[0][i] = uint32(i + 1)
		b[1][i] = uint32(10 * (i + 1))
	}
}

func main() {
	var buf [4]uint64
	fill(&buf)
	fmt.Println(buf)
}
