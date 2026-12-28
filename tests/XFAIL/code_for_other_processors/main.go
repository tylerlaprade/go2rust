package main

import (
	"fmt"

	"go2rust/tests/XFAIL/code_for_other_processors/sums"
)

func main() {
	fmt.Println(sums.Of(nil), sums.Of([]int64{1, 2, 3}), sums.Of([]int64{1 << 62, 1 << 62, 5}))
	defer func() { fmt.Println(recover()) }()
	fmt.Println(sums.Until([]int64{4, 5, 6}, 2), sums.Until([]int64{4, 5, 6}, 4))
}
