// A map keyed by an interface keys its entries by the value the interface
// holds: m[1] and m[k] with k an any holding 1 are one entry, and a struct,
// a defined type, an array, a pointer and nil are keys too (#440).
package main

import (
	"fmt"
	"math"
)

type P struct{ X, Y int }

type Count int

type Bag struct{ Items []int }

type Signal chan int

type Holder struct {
	Name string
	V    any
}

var keyCalls int

func sliceKey() []int {
	keyCalls++
	return []int{1}
}

// try reports the panic of a key Go cannot hash.
func try(f func()) {
	defer func() { fmt.Println("recovered:", recover()) }()
	f()
}

func lookup(m map[interface{}]string, k any) (string, bool) {
	v, ok := m[k]
	return v, ok
}

func main() {
	ma := map[any]int{}
	ma[1] = 2
	ma["s"] = 4
	var key any = "s"
	ma[key]++
	fmt.Println(ma[1], ma["s"], len(ma))

	m := map[interface{}]string{}
	var k any = P{1, 2}
	m[k] = "p"
	m[P{1, 2}] += "!"
	m[nil] = "nil"
	m[Count(3)] = "count"
	m[3] = "int"
	m[[2]int{1, 2}] = "array"
	x := 5
	px := &x
	m[px] = "ptr"
	fmt.Println(len(m), m[P{1, 2}], m[nil], m[Count(3)], m[3], m[[2]int{1, 2}], m[px], m[&x])
	v, ok := lookup(m, "missing")
	fmt.Println(v == "", ok)
	v, ok = lookup(m, 3)
	fmt.Println(v, ok)
	delete(m, nil)
	delete(m, k)
	_, ok = m[nil]
	fmt.Println(len(m), ok)

	counts := map[any]int{}
	for _, w := range []any{"a", 1, "a", 2.5, 1, true} {
		counts[w]++
	}
	fmt.Println(counts["a"], counts[1], counts[2.5], counts[true], len(counts))
	sum := 0
	for key, n := range counts {
		if s, isString := key.(string); isString {
			fmt.Println("string key", s, n)
		}
		sum += n
	}
	fmt.Println(sum)

	lit := map[any]string{1: "one", "two": "2", 3.5: "f"}
	fmt.Println(len(lit), lit[3.5], lit[1], lit["two"])
	fmt.Println(map[any]int{2: 1, 1: 2}, map[any]bool{"b": true, "a": false})

	nested := map[any]map[any]int{"o": {1: 2}}
	nested["o"][3] = 4
	fmt.Println(len(nested["o"]), nested["o"][1], nested["o"][3])
	clear(counts)
	fmt.Println(len(counts))

	// A struct declared in a function is a key too, and a NaN is equal to
	// no key, not even itself: each write makes an entry of its own.
	type K struct{ X int }
	var lk any = K{1}
	local := map[any]int{}
	local[lk] = 1
	local[K{1}]++
	nan := math.NaN()
	local[nan] = 1
	local[nan] = 2
	_, found := local[nan]
	delete(local, nan)
	fmt.Println(local[lk], len(local), found)

	// An array of floats and an unnamed struct are keys too.
	shapes := map[any]int{}
	shapes[[1]float64{1.5}] = 7
	shapes[struct{ X int }{1}] = 9
	fmt.Println(shapes[[1]float64{1.5}], shapes[struct{ X int }{1}], len(shapes))
	// An array holding a NaN is a key apart from an array of numbers, and
	// equal to no key, not even itself. -0 and +0 are one key.
	shapes[[1]float64{math.NaN()}] = 1
	shapes[[1]float64{math.NaN()}] = 2
	fmt.Println(shapes[[1]float64{1.5}], len(shapes))
	negZero := math.Copysign(0, -1)
	odd := [2]float64{negZero, math.NaN()}
	shapes[odd] = 3
	shapes[[2]float64{0, -1}] = 4
	shapes[[2]float64{negZero, 0}] = 5
	_, oddFound := shapes[odd]
	fmt.Println(shapes[[2]float64{0, -1}], shapes[[2]float64{0, 0}], oddFound, len(shapes))

	// A slice, a map or a struct that holds one is no key: the write, the
	// read and the increment panic, whatever the map holds.
	unhashable := map[any]int{}
	try(func() { unhashable[[]int{1}] = 7 })
	var mk any = map[string]int{}
	try(func() { _ = unhashable[mk] })
	var bag any = Bag{}
	try(func() { unhashable[bag]++ })
	var anys any = []any{1}
	try(func() { unhashable[anys] = 7 })
	fmt.Println(len(unhashable))
	// The key is evaluated before its hash panics.
	try(func() { _ = unhashable[sliceKey()] })
	fmt.Println(keyCalls)
	// A complex number is a key by its value, and one with a NaN part is
	// equal to no key.
	cx := map[any]int{}
	cx[complex(1, 2)] = 7
	cx[complex(1, 2)]++
	cx[complex64(complex(3, 4))] = 9
	cx[complex(math.NaN(), 0)] = 1
	cx[complex(math.NaN(), 0)] = 2
	fmt.Println(cx[complex(1, 2)], cx[complex64(complex(3, 4))], len(cx))
	var held any = complex(5, -6)
	fmt.Println(held, map[any]bool{held: true})
	// A defined channel type is a key by identity too, a struct holding a
	// slice panics with the name Go gives it, and fmt prints a NaN key
	// first.
	sig1, sig2 := make(Signal), make(Signal)
	signals := map[any]int{sig1: 1}
	signals[sig2] = 2
	signals[sig1]++
	fmt.Println(signals[sig1], signals[sig2], len(signals))
	try(func() { unhashable[struct{ X []int }{}] = 1 })
	fmt.Println(map[any]int{1.5: 1, math.NaN(): 2, -2.0: 3})
	// A struct with an interface field is a key by its fields' values,
	// and 1 and "1" in that field are two keys.
	holders := map[any]int{}
	holders[Holder{"a", 1}] = 1
	holders[Holder{"a", 1}]++
	holders[Holder{"a", "1"}] = 5
	fmt.Println(holders[Holder{"a", 1}], holders[Holder{"a", "1"}], len(holders))
	// A key looked up with the same boxed value it was stored with, whose
	// copies share the field, and -0 and +0 in the field are one key.
	var boxedHolder any = Holder{"z", 1}
	holders[boxedHolder] = 3
	holders[Holder{"n", negZero}] = 1
	holders[Holder{"n", 0.0}]++
	fmt.Println(holders[boxedHolder], holders[Holder{"n", 0.0}], len(holders))
	// A pointer to a slice is a key, though the slice it points at isn't.
	sl := []int{1}
	var boxedSlice any = sl
	_ = boxedSlice
	ptrKeys := map[any]int{}
	ptrKeys[&sl] = 7
	fmt.Println(ptrKeys[&sl], len(ptrKeys))

	// A channel is a key by its identity: a copy finds the entry, another
	// channel doesn't, and every nil channel is one key.
	c, d := make(chan int), make(chan int)
	var nilChan chan int
	chans := map[any]int{c: 7, d: 8}
	chans[nilChan] = 9
	var boxedChan any = c
	fmt.Println(chans[c], chans[boxedChan], chans[d], chans[nilChan], len(chans))

	// A variable whose value the right side reads too, and a range key,
	// go into the key as boxed copies.
	words := map[any]int{}
	for k, v := range map[string]int{"k": 4} {
		words[k] = v
	}
	s := "sv"
	words[s] = len(s)
	fmt.Println(words["k"], words["sv"], len(words))
}
