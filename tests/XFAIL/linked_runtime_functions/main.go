package main

import (
	"fmt"
	"math/big"
	"runtime"
	"slices"
	"time"
	"unsafe"
)

type (
	address = unsafe.Pointer
	face    struct{ typ, data address }
	slice   struct {
		data     address
		len, cap int
	}
	iterator struct{ key, elem, typ, state address }
	pair     struct {
		name  string
		count *int
	}
)

//go:linkname nanotime runtime.nanotime
func nanotime() int64

//go:linkname access runtime.mapaccess2
func access(typ, m, key address) (address, bool)

//go:linkname accessString runtime.mapaccess2_faststr
func accessString(typ, m address, key string) (address, bool)

//go:linkname access32 runtime.mapaccess2_fast32
func access32(typ, m address, key uint32) (address, bool)

//go:linkname access64 runtime.mapaccess2_fast64
func access64(typ, m address, key uint64) (address, bool)

//go:linkname remove runtime.mapdelete
func remove(typ, m, key address)

//go:linkname assign runtime.mapassign
func assign(typ, m, key address) address

//go:linkname assign64 runtime.mapassign_fast64
func assign64(typ, m address, key uint64) address

//go:linkname assignPointer runtime.mapassign_fast64ptr
func assignPointer(typ, m, key address) address

//go:linkname assignString runtime.mapassign_faststr
func assignString(typ, m address, key string) address

//go:linkname makemap runtime.makemap
func makemap(typ address, hint int, m address) address

//go:linkname mapiterinit runtime.mapiterinit
func mapiterinit(typ, m address, it *iterator)

//go:linkname mapiternext runtime.mapiternext
func mapiternext(it *iterator)

//go:linkname mallocgc runtime.mallocgc
func mallocgc(size uintptr, typ address, zero bool) address

//go:linkname newarray runtime.newarray
func newarray(typ address, n int) address

//go:linkname growslice runtime.growslice
func growslice(old address, newLen, oldCap, num int, typ address) slice

//go:linkname typedmemmove reflect.typedmemmove
func typedmemmove(typ, dst, src address)

//go:linkname typedmemclr reflect.typedmemclr
func typedmemclr(typ, dst address)

//go:linkname typedslicecopy reflect.typedslicecopy
func typedslicecopy(typ address, dst, src slice) int

//go:linkname shiftLeft math/big.shlVU
func shiftLeft(z, x []big.Word, s uint) big.Word

//go:linkname addProduct math/big.addMulVVW
func addProduct(z, x []big.Word, y big.Word) big.Word

//go:linkname multiplyAndAdd math/big.mulAddVWW
func multiplyAndAdd(z, x []big.Word, m, a big.Word) big.Word

func parts(v *any) *face { return (*face)(address(v)) }

func typeOf(v any) address { return parts(&v).typ }

func try(name string, f func()) {
	defer func() {
		r := recover()
		_, ok := r.(runtime.Error)
		fmt.Println(name, r, ok)
	}()
	f()
}

func maps() {
	var made any = map[uint64]string{1: "one"}
	f := parts(&made)
	for i := uint64(2); i < 40; i++ {
		*(*string)(assign64(f.typ, f.data, i)) = fmt.Sprint("value ", i)
	}
	m := made.(map[uint64]string)
	fmt.Println(len(m), m[1], m[39])
	for _, key := range []uint64{5, 500} {
		value, ok := access64(f.typ, f.data, key)
		fmt.Printf("%q %v\n", *(*string)(value), ok)
	}
	key := uint64(17)
	value, ok := access(f.typ, f.data, address(&key))
	fmt.Println(*(*string)(value), ok)
	key = 400
	value, ok = access(f.typ, f.data, address(&key))
	fmt.Printf("%q %v\n", *(*string)(value), ok)

	var it iterator
	var keys []uint64
	bytes := 0
	runtime.GC()
	for mapiterinit(f.typ, f.data, &it); it.key != nil; mapiternext(&it) {
		keys = append(keys, *(*uint64)(it.key))
		bytes += len(*(*string)(it.elem))
		runtime.GC()
	}
	slices.Sort(keys)
	fmt.Println(keys, bytes)
	mapiterinit(f.typ, nil, &it)
	fmt.Println(it.key == nil, it.elem == nil)

	for _, hint := range []int{-3, 0, 100} {
		var words any = map[string]pair{}
		w := parts(&words)
		w.data = makemap(w.typ, hint, nil)
		n := hint
		*(*pair)(assignString(w.typ, w.data, "a")) = pair{"first", &n}
		(*pair)(assignString(w.typ, w.data, "a")).name += " again"
		got, ok := accessString(w.typ, w.data, "a")
		absent, present := "b", "a"
		remove(w.typ, w.data, address(&absent))
		fmt.Println(len(words.(map[string]pair)), words.(map[string]pair)["a"].name, *(*pair)(got).count, ok)
		remove(w.typ, w.data, address(&present))
		fmt.Println(words)
	}

	var small any = map[uint32]bool{7: true}
	s := parts(&small)
	_, seven := access32(s.typ, s.data, 7)
	_, eight := access32(s.typ, s.data, 8)
	fmt.Println(seven, eight)

	n := 5
	var pointers any = map[*int]int{}
	p := parts(&pointers)
	*(*int)(assignPointer(p.typ, p.data, address(&n))) = 6
	fmt.Println(pointers.(map[*int]int)[&n])

	var nested any = map[[2]string]int{}
	d := parts(&nested)
	*(*int)(assign(d.typ, d.data, address(&[2]string{"x", "y"}))) = 8
	fmt.Println(nested)
	try("a nil map", func() { assign64(f.typ, nil, 1) })
	try("a key without a hash", func() {
		var any1 any = map[any]int{}
		k := any([]int{1})
		assign(parts(&any1).typ, parts(&any1).data, address(&k))
	})
}

func memory() {
	typ := typeOf(pair{})
	one := (*pair)(mallocgc(unsafe.Sizeof(pair{}), typ, true))
	fmt.Printf("%q %v\n", one.name, one.count == nil)
	n := 12
	*one = pair{"kept", &n}
	numbers := unsafe.Slice((*uint64)(mallocgc(80, nil, true)), 10)
	numbers[9] = 3
	fmt.Println(numbers, mallocgc(0, nil, false) != nil)

	many := unsafe.Slice((*pair)(newarray(typ, 6)), 6)
	typedmemmove(typ, address(&many[4]), address(one))
	fmt.Println(many[4].name, *many[4].count, many[5].count == nil, newarray(typ, 0) != nil)
	typedmemclr(typ, address(&many[4]))
	fmt.Println(many[4].count == nil)
	try("a negative length", func() { newarray(typ, -1) })
	try("a length too large", func() { newarray(typ, 1<<60) })
	try("a size too large", func() { newarray(typ, 1<<45) })

	grown := []pair{{"a", &n}, {"b", &n}, {"c", &n}}
	from := (*slice)(address(&grown))
	to := growslice(from.data, 8, from.cap, 5, typ)
	after := *(*[]pair)(address(&to))
	runtime.GC()
	fmt.Println(len(after), cap(after), after[2].name, *after[2].count, after[7].count == nil)
	for _, length := range []int{1, 5, 9, 33, 300, 5000} {
		bytes := growslice(nil, length, 0, length, typeOf(byte(0)))
		three := growslice(nil, length, length-1, length, typeOf([3]byte{}))
		words := growslice(nil, length, length/2, length, typeOf(0))
		empty := growslice(nil, length, 0, length, typeOf(struct{}{}))
		fmt.Println(bytes.len, bytes.cap, three.cap, words.cap, empty.cap, empty.data != nil)
	}
	try("growing to a negative length", func() { growslice(nil, -1, 0, 1, typ) })
	try("growing too far", func() { growslice(nil, 1<<60, 0, 1<<60, typ) })

	short := slice{address(&many[0]), 2, 2}
	fmt.Println(typedslicecopy(typ, short, to), many[0].name, many[1].name, many[2].count == nil)
}

func bigNumbers() {
	const most = ^big.Word(0)
	for _, length := range []int{0, 1, 3, 4, 9} {
		x, z := make([]big.Word, length), make([]big.Word, length)
		for i := range x {
			x[i], z[i] = most-big.Word(i), most/big.Word(i+2)
		}
		fmt.Println(addProduct(z, x, most-2), z)
		for _, by := range []uint{0, 1, 31} {
			fmt.Println(shiftLeft(z, x, by), z)
		}
		fmt.Println(multiplyAndAdd(z, x, most-6, 5), z)
		if length > 1 {
			fmt.Println(shiftLeft(x[1:], x[:length-1], 7), x)
		}
	}
}

func clock() {
	start, before := time.Now(), nanotime()
	time.Sleep(2 * time.Millisecond)
	passed := time.Duration(nanotime() - before)
	fmt.Println("clock", before > 0, passed >= 2*time.Millisecond, passed <= time.Since(start))
}

func main() {
	maps()
	memory()
	bigNumbers()
	clock()
}
