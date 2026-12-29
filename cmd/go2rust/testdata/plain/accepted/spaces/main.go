package main

import (
	"fmt"
	"strconv"
	"strings"
)

func main() {
	for _, s := range [6]string{"\u0085a\u00a0", "\u200bb", "\u3000c\v\f\r\n", "\u2028d", "\u180ee", "\x1cf"} {
		t := strings.TrimSpace(s)
		fmt.Println(len(t), t)
	}
	fmt.Println(strings.Contains("abc", ""), strings.HasPrefix("abc", "ab"), strings.HasSuffix("abc", "bc"), strconv.Itoa(-5)+"x")
}
