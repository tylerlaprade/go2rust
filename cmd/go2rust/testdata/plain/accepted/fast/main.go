package main

import (
	"fmt"
	"math"
)

func main() {
	fmt.Println(math.MaxInt8, math.MinInt8, math.MaxInt16, math.MinInt16, math.MaxInt32, math.MinInt32, int64(math.MaxInt64), int64(math.MinInt64), math.MaxUint8, math.MaxUint16, math.MaxUint32, uint64(math.MaxUint64))
}
