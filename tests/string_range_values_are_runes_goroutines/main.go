// Goroutines that range over strings: each sums, shifts and formats the
// runes it reads, which are int32s as Go's are, and sends them on.
package main

import (
	"fmt"
	"sort"
	"strings"
	"sync"
)

type Stat struct {
	Word  string
	Sum   rune
	First rune
	Upper int
}

func rot13(r rune) rune {
	switch {
	case r >= 'a' && r <= 'z':
		return 'a' + (r-'a'+13)%26
	case r >= 'A' && r <= 'Z':
		return 'A' + (r-'A'+13)%26
	}
	return r
}

func main() {
	words := []string{"Go", "Rust", "café", "naïve"}
	stats := make(chan Stat, len(words))
	var wg sync.WaitGroup
	for _, w := range words {
		wg.Add(1)
		go func() {
			defer wg.Done()
			st := Stat{Word: w}
			for i, c := range w {
				st.Sum += c
				if i == 0 {
					st.First = c
				}
				if c >= 'A' && c <= 'Z' {
					st.Upper++
				}
			}
			stats <- st
		}()
	}
	wg.Wait()
	close(stats)
	var all []Stat
	for st := range stats {
		all = append(all, st)
	}
	sort.Slice(all, func(i, j int) bool { return all[i].Word < all[j].Word })
	for _, st := range all {
		fmt.Printf("%-6s sum=%d first=%c(%d) upper=%d\n", st.Word, st.Sum, st.First, st.First, st.Upper)
	}

	encoded := make([]string, len(words))
	for i, w := range words {
		wg.Add(1)
		go func() {
			defer wg.Done()
			var sb strings.Builder
			for _, c := range w {
				sb.WriteRune(rot13(c))
			}
			encoded[i] = sb.String()
		}()
	}
	wg.Wait()
	fmt.Println(encoded)

	runes := make(chan rune)
	go func() {
		for _, c := range "héllo" {
			runes <- c
		}
		close(runes)
	}()
	var total rune
	var seen []string
	for c := range runes {
		total += c
		seen = append(seen, fmt.Sprintf("%x", c))
	}
	fmt.Println(total, strings.Join(seen, " "))
}
