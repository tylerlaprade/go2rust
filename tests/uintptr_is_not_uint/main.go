package main

import (
	"errors"
	"fmt"
	"math"
	"reflect"
	"runtime"
	"sort"
	"strings"
	"sync/atomic"
	"unsafe"
)

type own struct{ n uintptr }

func (o *own) Add(d uintptr) uintptr { o.n += d; return o.n }

type handle uintptr

func (h handle) Next() handle { return h + 1 }

type embeds struct {
	uintptr
	name string
}

type adder interface{ Add(uintptr) uintptr }
type uintAdder interface{ Add(uint) uint }

type words = uintptr

const page uintptr = 4096
const top = ^uintptr(0)

var global uintptr = 7
var table = [...]uintptr{1, 2, 1 << 40, top}
var names = map[uintptr]string{0: "zero", page: "page"}

type unsigned interface {
	~uint | ~uint32 | ~uint64 | ~uintptr
}

func sum[T unsigned](xs ...T) T {
	var s T
	for _, x := range xs {
		s += x
	}
	return s/2 + s%2<<1
}

func only[T ~uintptr](x T) (T, uintptr, T) {
	x++
	return x &^ 3, uintptr(x) + 1, T(5)
}

func exact[T uintptr](x T) T { return -x }

func kind(v any) string {
	switch v := v.(type) {
	case uint:
		return fmt.Sprint("uint ", v+1)
	case uintptr:
		return fmt.Sprint("uintptr ", v+1)
	case handle:
		return fmt.Sprint("handle ", v+1)
	case []uint:
		return "[]uint"
	case []uintptr:
		return "[]uintptr"
	case func(uint) uint:
		return "func(uint) uint"
	case func(uintptr) uintptr:
		return "func(uintptr) uintptr"
	case map[uintptr]uint:
		return "map[uintptr]uint"
	case map[uint]uintptr:
		return "map[uint]uintptr"
	case *uintptr:
		return fmt.Sprint("*uintptr ", *v)
	case [2]uintptr:
		return fmt.Sprint("[2]uintptr ", v[1])
	case chan uintptr:
		return "chan uintptr"
	}
	return fmt.Sprintf("other %T", v)
}

func try(f func()) {
	defer func() {
		r := recover()
		var e runtime.Error
		if err, ok := r.(error); ok && errors.As(err, &e) {
			fmt.Println("runtime error:", e)
		} else {
			fmt.Printf("%T %v\n", r, r)
		}
	}()
	f()
}

func arithmetic(a, b uintptr) {
	fmt.Println(a+b, a-b, a*b, a/b, a%b, a&b, a|b, a^b, a&^b, a<<3, a>>1, -a, ^a, +a)
	fmt.Println(a == b, a != b, a < b, a <= b, a > b, a >= b, min(a, b, 3), max(a, b))
	fmt.Println(a/10, a%10, b/7, (a+page)/4096, 1<<b, uint(1)<<b)
	x := a
	x += b
	x -= 1
	x *= 3
	x /= 2
	x %= 100
	x &= 0xff
	x |= 0x100
	x ^= 1
	x <<= 2
	x >>= 1
	x &^= 2
	x++
	x--
	fmt.Println(x)
	x, a = a, x
	fmt.Println(x, a, b == 0 || a > 1)
}

func conversions(u uintptr, f float64, i int) {
	fmt.Println(int(u), int8(u), uint8(u), uint(u), uint64(u), int64(u), float64(u), float32(u))
	fmt.Println(uintptr(f), uintptr(i), uintptr(uint8(i)), uintptr(int32(i)), handle(u), uintptr(handle(u)), handle(i))
	fmt.Println(uintptr(math.MaxUint32), words(3), uintptr('a'), string(rune(u)))
	fmt.Println(float64(top) > 1e19, uintptr(uint64(1)<<63))
}

func main() {
	var v any = uintptr(1)
	_, isUint := v.(uint)
	n, isUintptr := v.(uintptr)
	fmt.Printf("%T %v %v %v\n", v, isUint, isUintptr, n)
	fmt.Println(reflect.TypeOf(new(own)).Method(0).Type)
	fmt.Println(v == any(uint(1)), v == any(uintptr(1)), any(handle(1)) == v)

	arithmetic(1000, 7)
	arithmetic(top, 2)
	conversions(200, 3.9, -1)

	for _, x := range []any{uint(1), uintptr(1), handle(1), []uint{1}, []uintptr{1}, func(u uint) uint { return u },
		func(u uintptr) uintptr { return u }, map[uintptr]uint{}, map[uint]uintptr{}, &global, [2]uintptr{1, 2},
		make(chan uintptr), embeds{4, "x"}, struct{ A uintptr }{5}, own{6}, new(own).Add} {
		fmt.Println(kind(x), reflect.TypeOf(x))
	}

	fmt.Printf("%v %d %x %X %#x %o %b %#v %T\n", page, page, page, page, page, page, page, page, page)
	fmt.Printf("%v %+v %#v\n", embeds{4, "x"}, embeds{4, "x"}, embeds{4, "x"})
	fmt.Printf("%#v %#v %#v\n", table, names[page], []handle{1, 2})
	fmt.Println(len(table), cap(table[:2]), names[0], names[page], names[1] == "")

	fmt.Println(sum(uintptr(3), 4), sum(uint(3), 4), sum(handle(3), 5))
	fmt.Println(only(uintptr(9)))
	fmt.Println(only(handle(9)))
	fmt.Println(exact(uintptr(1)), handle(3).Next())
	fmt.Printf("%T %T\n", sum[uintptr], sum[uint])

	o := &own{1}
	var a adder = o
	_, wrong := any(o).(uintAdder)
	f := o.Add
	fmt.Println(a.Add(2), f(3), (*own).Add(o, page), wrong)

	for i := range uintptr(3) {
		table[i] += i
	}
	for i, x := range table {
		fmt.Print(i, "=", x, " ")
	}
	fmt.Println()
	s := []string{"a", "b", "c"}
	i := uintptr(1)
	fmt.Println(s[i], s[i:], "hello"[i], table[i+1])
	try(func() { fmt.Println(s[i+5]) })
	try(func() { fmt.Println(page / (i - 1)) })
	try(func() { panic(page) })
	try(func() { fmt.Println(any(i).(uint)) })
	try(func() { fmt.Println(any(uint(1)).(uintptr)) })

	b := [4]int32{10, 20, 30, 40}
	p := unsafe.Pointer(&b[0])
	q := (*int32)(unsafe.Pointer(uintptr(p) + 2*unsafe.Sizeof(b[0])))
	fmt.Println(*q, unsafe.Sizeof(uintptr(0)), unsafe.Offsetof(embeds{}.name), unsafe.Alignof(i), *(*int32)(unsafe.Add(p, i*4)))
	fmt.Println(uintptr(unsafe.Pointer(&b[3]))-uintptr(p), uintptr(unsafe.Pointer(nil)))

	var c uintptr
	var d atomic.Uintptr
	fmt.Println(atomic.AddUintptr(&c, 5), atomic.CompareAndSwapUintptr(&c, 5, 6), atomic.LoadUintptr(&c), atomic.SwapUintptr(&c, 9))
	atomic.StoreUintptr(&c, page)
	d.Store(c)
	fmt.Println(d.Add(1), d.Load(), d.CompareAndSwap(1, 2), d.Swap(3), d.And(1), d.Or(8), d.Load(), c)

	rv := reflect.ValueOf(&c).Elem()
	rv.SetUint(12)
	fmt.Println(rv.Kind(), rv.Uint(), rv.Interface() == any(uintptr(12)), rv.Type() == reflect.TypeFor[uintptr](), rv.Type() == reflect.TypeFor[uint]())
	fmt.Println(reflect.TypeFor[uint]().ConvertibleTo(rv.Type()), reflect.TypeFor[uint]().AssignableTo(rv.Type()), reflect.ValueOf(uint(8)).Convert(rv.Type()))
	made := reflect.MakeSlice(reflect.TypeFor[[]uintptr](), 2, 2)
	made.Index(1).Set(rv)
	fmt.Printf("%T %v %v\n", made.Interface(), made.Interface(), reflect.SliceOf(rv.Type()) == reflect.TypeFor[[]uintptr]())
	out := reflect.ValueOf(o.Add).Call([]reflect.Value{rv})
	fmt.Println(out[0].Type(), out[0])
	m := reflect.MakeMap(reflect.MapOf(rv.Type(), reflect.TypeFor[string]()))
	m.SetMapIndex(rv, reflect.ValueOf("twelve"))
	fmt.Println(m.Type(), m.Interface().(map[uintptr]string)[12])

	pc, _, _, ok := runtime.Caller(0)
	pcs := make([]uintptr, 4)
	fmt.Printf("%T %v %v %s\n", pc, ok, runtime.Callers(0, pcs) > 1, runtime.FuncForPC(pc).Name())
	fr, _ := runtime.CallersFrames(pcs).Next()
	fmt.Printf("%T %T %v\n", fr.PC, fr.Entry, fr.PC != 0)
	ft, _ := reflect.TypeOf(fr).FieldByName("PC")
	fmt.Println(ft.Type, reflect.TypeOf(runtime.Callers), reflect.TypeOf(atomic.AddUintptr))

	ch := make(chan uintptr, 1)
	ch <- page
	select {
	case x := <-ch:
		fmt.Println(x)
	}
	xs := append([]uintptr{5, 3}, table[1:3]...)
	sort.Slice(xs, func(i, j int) bool { return xs[i] < xs[j] })
	fmt.Println(xs, strings.Repeat("ab", int(xs[0])))
	switch g := global; g {
	case 6:
		fmt.Println("six")
	case page, 7:
		fmt.Println("seven")
	}
	var e error = fmt.Errorf("at %#x: %w", page, errors.New("bad"))
	fmt.Println(e, func() (r uintptr) { defer func() { r *= 2 }(); return page }())
}
