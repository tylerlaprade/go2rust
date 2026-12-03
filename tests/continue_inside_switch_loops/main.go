// A bare continue inside a switch that has a break before its case's end,
// inside a labeled switch, or inside a select continues the enclosing loop,
// though the translation makes each of them a Rust loop or labeled block.
package main

import "fmt"

func classify(words []string) []string {
	var out []string
	for i := 0; i < len(words); i++ {
		w := words[i]
		switch {
		case w == "":
			continue
		case w[0] == '#':
			if len(w) > 3 {
				break
			}
			out = append(out, "short-tag:"+w)
			continue
		default:
			for _, r := range w {
				if r == '!' {
					out = append(out, "bang:"+w)
					break
				}
			}
		}
		out = append(out, "word:"+w)
	}
	return out
}

func ranged(items []any) (n int) {
outer:
	for _, it := range items {
		switch v := it.(type) {
		case int:
			if v < 0 {
				break
			}
			if v == 0 {
				continue
			}
			n += v
		case string:
			for range v {
				continue outer
			}
			n += 1000
		}
		n += 100
	}
	return n
}

func labeledSwitch(xs []int) int {
	sum := 0
	for _, x := range xs {
	sw:
		switch {
		case x > 5:
			if x == 7 {
				break sw
			}
			if x == 9 {
				continue
			}
			sum += x
		}
		sum += 1
	}
	return sum
}

func main() {
	fmt.Println(classify([]string{"a", "", "#ab", "#long", "hey!", "x"}))
	fmt.Println(ranged([]any{1, 0, -1, "s", "", 5}))
	fmt.Println(labeledSwitch([]int{1, 6, 7, 9, 10}))
}
