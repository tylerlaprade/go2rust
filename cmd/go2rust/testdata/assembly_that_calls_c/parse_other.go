//go:build !windows || !arm64

package main

import (
	"strconv"
	"strings"
)

func parse(text string) (float64, string) {
	end := strings.IndexFunc(text, func(r rune) bool { return !strings.ContainsRune("0123456789+-.e", r) })
	if end < 0 {
		end = len(text)
	}
	n, err := strconv.ParseFloat(text[:end], 64)
	if err != nil {
		return 0, text
	}
	return n, text[end:]
}
