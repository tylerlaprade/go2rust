// Package stats is called from goroutines with the loop's range values.
package stats

func Sum(xs []int) (int, int) {
	t := 0
	for _, x := range xs {
		t += x
	}
	return t, len(xs)
}

func Total(xs []int) int {
	t, _ := Sum(xs)
	return t
}

func Label(i int, words []string) string {
	if len(words) == 0 {
		return "-"
	}
	return words[i%len(words)]
}
