package main

import (
	"fmt"
	"math"
	"strconv"
	"strings"
)

func main() {
	for _, s := range [5]string{"", "\t\u00a0Å 海\u3000", "\u200b", "\x00", "é"} {
		for _, t := range [4]string{"", "Å", "海", "é"} {
			fmt.Println(strings.Contains(s, t), strings.HasPrefix(s, t), strings.HasSuffix(s, t), strings.TrimSpace(s))
		}
	}
	fmt.Println(strconv.Itoa(math.MinInt), strconv.Itoa(math.MaxInt), strconv.Itoa(0))
}
