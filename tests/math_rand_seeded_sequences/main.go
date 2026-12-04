// math/rand is translated from Go's source: a generator seeded with
// rand.NewSource(42) gives Go's own sequence for Intn, Float64, Perm,
// Shuffle and Int63.
package main

import (
	"container/list"
	"fmt"
	"math/rand"
	"strconv"
	"unicode"
)

func main() {
	r := rand.New(rand.NewSource(42))
	fmt.Println(r.Intn(100), r.Intn(100), r.Float64() < 1, r.Perm(5))
	xs := []int{1, 2, 3, 4, 5}
	r.Shuffle(len(xs), func(i, j int) { xs[i], xs[j] = xs[j], xs[i] })
	fmt.Println(xs, r.Int63()%1000)
	l := list.New()
	l.PushBack(1)
	l.PushFront(0)
	e := l.PushBack(3)
	l.InsertBefore(2, e)
	for x := l.Front(); x != nil; x = x.Next() {
		fmt.Print(x.Value, " ")
	}
	fmt.Println(l.Len())
	b := []byte("n=")
	b = strconv.AppendInt(b, -42, 10)
	b = strconv.AppendQuote(b, "q")
	fmt.Println(string(b), unicode.IsUpper('Ä'), unicode.ToLower('Ä') == 'ä', string(unicode.ToTitle('ß')))
}
