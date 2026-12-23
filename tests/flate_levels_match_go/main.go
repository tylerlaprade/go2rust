package main

import (
	"bytes"
	"compress/flate"
	"fmt"
	"io"
	"strings"
)

func main() {
	texts := []string{"abcdefghijklmnopqrstuvwxyz", strings.Repeat("the quick brown fox ", 12), strings.Repeat("the quick brown fox jumps over the lazy dog. ", 40)}
	for _, level := range []int{-2, -1, 0, 1, 2, 3, 4, 5, 6, 7, 9} {
		for _, text := range texts {
			var out bytes.Buffer
			w, _ := flate.NewWriter(&out, level)
			w.Write([]byte(text))
			w.Close()
			n := out.Len()
			sum := 0
			for _, b := range out.Bytes() {
				sum = sum*31 + int(b)
				sum %= 1000003
			}
			back, err := io.ReadAll(flate.NewReader(&out))
			fmt.Println(level, len(text), n, sum, string(back) == text, err)
		}
	}
}
