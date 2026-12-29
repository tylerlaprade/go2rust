package main

import (
	"fmt"
	"math"
	"reflect"
	"time"
	"unsafe"
)

type Money int64

func (m Money) count() uint { return uint(-m) }

type Ratio float32

type Big uint64

type Point struct {
	X, Y  int
	Far   int64
	Scale float64
	Cost  Money
}

type Box[T any] struct {
	Value T
	Count int64
}

type Shape interface{ Area() float64 }

type Square float64

func (s Square) Area() float64 { return float64(s) * float64(s) }

const (
	Limit       = 5_000_000_000
	Half        = 0.5
	Tiny  Money = -1
	Room  Ratio = 1.5
)

var counter int64 = 6_000_000_000

func kind(v any) string { return fmt.Sprintf("%T:%v", v, v) }

func same[T any](v T) T { return v }

func many(vs ...any) string {
	s := ""
	for _, v := range vs {
		s += kind(v) + " "
	}
	return s
}

func sum(vs ...int64) (total int64) {
	for _, v := range vs {
		total += v
	}
	return
}

func pair() (int64, float32) { return 7_000_000_000, 0.1 }

func deferred() (n int64, f float32) {
	defer func() { n += 8_000_000_000 }()
	return 1, 2.5
}

func scale(x float64, n int64) float64 { return x*3 + 1 - 2/x + float64(n%7)*0.25 }

func add[T int64 | float64](a T) T { return a + 3 }

func main() {
	fmt.Println(kind(3), kind(3.5), kind(int64(9)), kind(Money(4)), kind(Limit), kind(Half), kind(Tiny), kind(Room))
	fmt.Println(many(1, 2.0, int8(3), uint64(math.MaxUint64), -5, 1e300, float32(0.1)))
	fmt.Println(kind(same(5)), kind(same(6.5)), kind(same[int64](7)), kind(same([]int{1, 2})))

	x := 40
	y := 2.5
	var z int64 = 5_000_000_000
	x, z = x+2, z*2
	x += 1
	x -= -3
	x *= 100_000
	x *= 100_000
	z /= 3
	z <<= 2
	y /= 2
	y -= 0.125
	counter += 1
	counter++
	counter %= 4_000_000_000
	fmt.Println(x, y, z, counter, kind(x), kind(y), kind(z), 10-x, 3 < x, x == 460000000000)
	fmt.Println(scale(1.5, 9_000_000_005), add(int64(4)), add(1.5), sum(1, 2, 3_000_000_000), sum())
	fmt.Println(pair())
	fmt.Println(deferred())

	p := Point{X: 1, Y: -2, Far: 3_000_000_000, Scale: 4, Cost: 5}
	p.X, p.Far = 9, 4_000_000_000
	p.Cost += 10
	p.Scale *= 1.5
	fmt.Println(p, kind(p.Cost), Box[int64]{Value: 6_000_000_000, Count: 1}, Box[any]{Value: 7, Count: 2}, Box[float32]{0.1, 3})

	ints := []int{1, 2, 3}
	wide := [...]int64{3: 4_000_000_000, 0: 1}
	gaps := []uint8{2: 200, 4: 100}
	nested := [][]float64{{1, 2.5}, {}, {3}}
	first := []any{1, 2.5, int8(3), nil, Money(4)}
	errs := []error{nil, fmt.Errorf("bad"), nil}
	filled := [200]int16{100: 7, 150: -8}
	ints = append(ints, 4, -5)
	ints[0] = 6
	ints[len(ints)-1] += 7
	fmt.Println(ints, wide, gaps, nested, len(first), errs, filled[100]+filled[150], ints[1:3], ints[:2], wide[3])
	for _, v := range first {
		fmt.Print(kind(v), " ")
	}
	fmt.Println()

	names := map[int64]float32{1: 0.1, 2: 0.2, 5_000_000_000: 3}
	names[2] += 1
	names[4] = 5
	delete(names, 1)
	either := map[any]any{1: 2, 2.5: int8(3), "a": 4}
	fmt.Println(names[2], names[5_000_000_000], len(names), kind(either[1]), kind(either[2.5]), either[int64(1)] == nil, kind(either["a"]))

	ch := make(chan int64, 2)
	ch <- 5_000_000_000
	var out any = 5
	var shape Shape = Square(3)
	fmt.Println(<-ch, kind(out), out == 5, out == int64(5), out != 5.0, shape.Area(), shape == Square(3))

	var u uint8 = 250
	u += 10
	var i8 int8 = 127
	i8++
	var f32 float32 = 16777216
	f32 += 1
	var big Big = math.MaxUint64
	big += 2
	fmt.Println(u, i8, f32, big, ^x, -y, u&15|64, u^0xff, x&^3, 1<<uint(u), int64(1)<<40)

	n := new(int64)
	*n = 4_000_000_000
	*n *= 2
	q := &[]int{5, 6}
	(*q)[1] = 7
	fmt.Println(*n, *q, max(x, 3), min(y, 2), max(2, *n, 1), cap(make([]int, 2, 10)))
	switch {
	case x > 3_000_000_000:
		fmt.Println("wide")
	}
	switch v := y; v {
	case 1, 1.125:
		fmt.Println("a float", v)
	}
	switch out {
	case 4, 5:
		fmt.Println("an int in an interface")
	}
	fmt.Println(reflect.ValueOf(1).Kind(), reflect.ValueOf(2.0).Kind(), reflect.TypeOf([]any{1}[0]), 2*time.Second, time.Duration(x)*3)
	f := func(a int64, b ...float32) any { return a + 1 }
	fmt.Println(kind(f(5_000_000_000, 1, 2)), kind(func() any { return 8 }()), complex(1, 2)*2, kind(3+4i))
	const far, tenth, low = Big(1 << 40), Ratio(0.1), Money(-7)
	println(far, tenth, low, Money(3), Tiny)
	fmt.Println(low+p.Cost, p.Cost/2, Money(9)-p.Cost, p.Cost*low, far+big, -low, int(low), float64(tenth), 1<<low.count(), far>>low.count())
	fmt.Println(ints[Big(1)], ints[unsafe.Sizeof(z)-7:], ints[:Money(2)], [3]int64{1, 2, 3}[Big(2)])
	hint := map[int]int64(make(map[int]int64, 5_000_000_000/1_000_000_000))
	var _ int64 = 5_000_000_000
	_, big = 6_000_000_000, 5
	fmt.Println(len(hint), big)
	defer func() { fmt.Println(recover()) }()
	defer func(at uintptr) { _ = ints[at] }(unsafe.Sizeof(p))
	for i := range 3 {
		fmt.Print(kind(i), " ")
	}
	for i := 0; i < 3; i += 2 {
		fmt.Print(kind(i), " ")
	}
	fmt.Println()
}
