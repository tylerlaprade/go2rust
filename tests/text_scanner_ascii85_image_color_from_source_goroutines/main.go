// text/scanner, encoding/ascii85 and image/color translated from source,
// used from goroutines.
package main

import (
	"encoding/ascii85"
	"fmt"
	"image/color"
	"strings"
	"sync"
	"text/scanner"
)

func tokens(src string) []string {
	var s scanner.Scanner
	s.Init(strings.NewReader(src))
	var out []string
	for tok := s.Scan(); tok != scanner.EOF; tok = s.Scan() {
		out = append(out, scanner.TokenString(tok))
	}
	return out
}

func main() {
	var wg sync.WaitGroup
	results := make([]string, 3)
	wg.Add(3)
	go func() { defer wg.Done(); results[0] = fmt.Sprint(tokens("a = b + 1.5")) }()
	go func() {
		defer wg.Done()
		dst := make([]byte, ascii85.MaxEncodedLen(4))
		n := ascii85.Encode(dst, []byte{0, 0, 0, 0})
		back := make([]byte, 4)
		m, _, err := ascii85.Decode(back, dst[:n], true)
		results[1] = fmt.Sprint(string(dst[:n]), m, back, err)
	}()
	go func() {
		defer wg.Done()
		g := color.GrayModel.Convert(color.NRGBA{10, 200, 30, 255}).(color.Gray)
		results[2] = fmt.Sprint(g.Y)
	}()
	wg.Wait()
	for _, r := range results {
		fmt.Println(r)
	}
}
