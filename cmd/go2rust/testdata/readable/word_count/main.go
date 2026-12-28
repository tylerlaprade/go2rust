package main

import (
	"bufio"
	"fmt"
	"os"
	"sort"
	"strings"
	"unicode"
)

const text = `The quick brown fox jumps over the lazy dog.
The dog sleeps; the fox does not.

Café, naïve, CAFÉ!`

type Count struct {
	Word  string
	Times int
}

func words(line string) []string {
	return strings.FieldsFunc(strings.ToLower(line), func(r rune) bool {
		return !unicode.IsLetter(r)
	})
}

func countWords(scanner *bufio.Scanner) (map[string]int, map[int][]string, error) {
	counts := make(map[string]int)
	byLength := map[int][]string{}
	for scanner.Scan() {
		for _, word := range words(scanner.Text()) {
			if counts[word] == 0 {
				n := len([]rune(word))
				byLength[n] = append(byLength[n], word)
			}
			counts[word]++
		}
	}
	return counts, byLength, scanner.Err()
}

func top(counts map[string]int, n int) []Count {
	ranked := make([]Count, 0, len(counts))
	for word, times := range counts {
		ranked = append(ranked, Count{word, times})
	}
	sort.Slice(ranked, func(i, j int) bool {
		if ranked[i].Times != ranked[j].Times {
			return ranked[i].Times > ranked[j].Times
		}
		return ranked[i].Word < ranked[j].Word
	})
	if len(ranked) > n {
		ranked = ranked[:n]
	}
	return ranked
}

func reverse(s string) string {
	runes := []rune(s)
	for i, j := 0, len(runes)-1; i < j; i, j = i+1, j-1 {
		runes[i], runes[j] = runes[j], runes[i]
	}
	return string(runes)
}

func main() {
	counts, byLength, err := countWords(bufio.NewScanner(strings.NewReader(text)))
	if err != nil {
		fmt.Fprintln(os.Stderr, err)
		os.Exit(1)
	}
	for _, c := range top(counts, 4) {
		fmt.Printf("%-5s %s\n", c.Word, strings.Repeat("*", c.Times))
	}

	fmt.Println(byLength[5], len(byLength))
	delete(counts, "the")
	if _, ok := counts["the"]; !ok {
		fmt.Println("the is gone,", len(counts), "words left")
	}

	for i, r := range "né" {
		fmt.Print(i, ":", string(r), " ")
	}
	fmt.Println(reverse("naïve"))

	letters := []string{"a", "b", "c", "d", "e"}
	middle := letters[1:3]
	middle = append(middle, "X")
	copy(letters, []string{"A"})
	fmt.Println(letters, middle, len(middle), cap(middle))
}
