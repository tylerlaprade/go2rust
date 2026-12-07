// Package dep has generic functions over channels and a generic struct
// whose type parameter is constrained to a slice type.
package dep

func Drain[E any](ch chan E) []E {
	var out []E
	for v := range ch {
		out = append(out, v)
	}
	return out
}

func Send[E any](ch chan E, v E) { ch <- v }

type Rows[S ~[]map[string]int] struct{ S S }

func (r Rows[S]) Last() map[string]int { return r.S[len(r.S)-1] }

func (r Rows[S]) Total(key string) int {
	sum := 0
	for _, row := range r.S {
		sum += row[key]
	}
	return sum
}
