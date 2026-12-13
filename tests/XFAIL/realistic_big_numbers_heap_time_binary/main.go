package main

import (
	"container/heap"
	"container/list"
	"encoding/binary"
	"encoding/hex"
	"fmt"
	"hash/crc32"
	"math"
	"math/big"
	"math/bits"
	"math/cmplx"
	"sort"
	"strconv"
	"time"
)

type Task struct {
	Name     string
	Priority int
	index    int
}

type PQ []*Task

func (pq PQ) Len() int { return len(pq) }
func (pq PQ) Less(i, j int) bool {
	if pq[i].Priority != pq[j].Priority {
		return pq[i].Priority > pq[j].Priority
	}
	return pq[i].Name < pq[j].Name
}
func (pq PQ) Swap(i, j int) {
	pq[i], pq[j] = pq[j], pq[i]
	pq[i].index = i
	pq[j].index = j
}
func (pq *PQ) Push(x any) {
	t := x.(*Task)
	t.index = len(*pq)
	*pq = append(*pq, t)
}
func (pq *PQ) Pop() any {
	old := *pq
	n := len(old)
	t := old[n-1]
	old[n-1] = nil
	*pq = old[:n-1]
	t.index = -1
	return t
}

type Matrix [3][3]float64

func (a Matrix) Mul(b Matrix) (c Matrix) {
	for i := range 3 {
		for j := range 3 {
			for k := range 3 {
				c[i][j] += a[i][k] * b[k][j]
			}
		}
	}
	return
}

func fib(n int) *big.Int {
	a, b := big.NewInt(0), big.NewInt(1)
	for range n {
		a.Add(a, b)
		a, b = b, a
	}
	return a
}

func main() {
	pq := &PQ{}
	heap.Init(pq)
	for i, n := range []string{"write", "test", "deploy", "review", "plan"} {
		heap.Push(pq, &Task{Name: n, Priority: (i * 7) % 4})
	}
	t := (*pq)[2]
	t.Priority = 10
	heap.Fix(pq, t.index)
	for pq.Len() > 0 {
		t := heap.Pop(pq).(*Task)
		fmt.Printf("%s:%d ", t.Name, t.Priority)
	}
	fmt.Println()

	l := list.New()
	for i := 1; i <= 5; i++ {
		l.PushBack(i * i)
	}
	l.MoveToFront(l.Back())
	l.Remove(l.Front().Next())
	for e := l.Front(); e != nil; e = e.Next() {
		fmt.Print(e.Value, " ")
	}
	fmt.Println(l.Len())

	fmt.Println(fib(100), fib(10).String())
	f := new(big.Int)
	f.MulRange(1, 30)
	fmt.Println(f, f.BitLen(), new(big.Int).Mod(f, big.NewInt(1000007)))
	r := big.NewRat(3, 4)
	r.Add(r, big.NewRat(5, 6))
	fmt.Println(r, r.FloatString(5))
	x, _ := new(big.Float).SetPrec(100).SetString("1.1")
	fmt.Println(x.Text('g', 25), new(big.Int).Exp(big.NewInt(2), big.NewInt(127), nil))
	p := big.NewInt(2147483647)
	fmt.Println(p.ProbablyPrime(20), new(big.Int).GCD(nil, nil, big.NewInt(462), big.NewInt(1071)))

	fmt.Println(math.MaxInt64, math.MinInt64, uint64(math.MaxUint64), math.SmallestNonzeroFloat64, math.MaxFloat32)
	fmt.Println(math.Inf(1), -math.Inf(1), math.NaN(), math.Copysign(0, -1), 1/math.Inf(-1))
	fmt.Println(math.Floor(-2.5), math.Ceil(-2.5), math.Round(-2.5), math.RoundToEven(2.5), math.Trunc(-2.7))
	fmt.Println(math.Sqrt(2), math.Cbrt(27), math.Log2(1024), math.Log10(0.001), math.Exp(1))
	fmt.Println(7/2, -7/2, 7%3, -7%3, 7.0/2, 1<<10, 0x7f^0x0f, 6&^3)
	var i8 int8 = 127
	i8++
	var u8 uint8 = 0
	u8--
	var u32 uint32 = 1 << 31
	big7, neg, m1 := 70000, -3.99, int8(-1)
	fmt.Println(i8, u8, u32<<1, int32(u32), uint16(big7), int(neg), uint8(m1))
	fmt.Println(bits.OnesCount(255), bits.LeadingZeros64(1), bits.TrailingZeros(8), bits.Reverse8(1), bits.RotateLeft32(1, -1))
	hi, lo := bits.Mul64(math.MaxUint64, 3)
	fmt.Println(hi, lo)
	c := complex(3, 4)
	fmt.Println(c, real(c), imag(c), cmplx.Abs(c), c*c, cmplx.Sqrt(-1), cmplx.Exp(1i*math.Pi))
	fmt.Printf("%.3f %8.2e %g %G %v %v\n", math.Pi, 123456.789, 1e21, 1e-7, float32(0.1), 0.1+0.2)
	fmt.Println(strconv.FormatFloat(1.0/3, 'f', 10, 32), strconv.FormatFloat(2.5e-8, 'g', -1, 64), strconv.FormatFloat(123.0, 'e', 3, 64))

	m := Matrix{{1, 2, 0}, {0, 1, 3}, {4, 0, 1}}
	id := Matrix{{1, 0, 0}, {0, 1, 0}, {0, 0, 1}}
	fmt.Println(m.Mul(id) == m, m.Mul(m))

	buf := make([]byte, 12)
	binary.LittleEndian.PutUint32(buf, 0xdeadbeef)
	binary.BigEndian.PutUint64(buf[4:], 0x0102030405060708)
	fmt.Println(hex.EncodeToString(buf), binary.BigEndian.Uint16(buf), crc32.ChecksumIEEE([]byte("hello")))
	vb := binary.AppendUvarint(nil, 300)
	v, n := binary.Uvarint(vb)
	fmt.Println(vb, v, n)
	fmt.Print(hex.Dump([]byte("go2rust translates")))

	d := 90*time.Minute + 30*time.Second + 250*time.Millisecond
	fmt.Println(d, d.Hours(), d.Truncate(time.Minute), d.Round(time.Hour), time.Duration(1500)*time.Microsecond)
	t0 := time.Date(2024, time.February, 28, 23, 30, 0, 0, time.UTC)
	t1 := t0.Add(2 * time.Hour)
	fmt.Println(t1, t1.Weekday(), t1.YearDay(), t1.Sub(t0), t1.After(t0))
	fmt.Println(t0.Format(time.RFC3339), t1.Format("Mon Jan 2 15:04:05 2006"), t0.Format("02/01/06 3:04PM"))
	t2 := t0.AddDate(0, 1, 1)
	fmt.Println(t2.Format(time.DateOnly), t2.Unix(), t0.Truncate(24*time.Hour).Format(time.Kitchen))
	pt, err := time.Parse("2006-01-02 15:04", "2026-12-13 09:41")
	fmt.Println(pt, err, pt.Month(), int(pt.Month()))
	_, err = time.Parse(time.RFC3339, "not a time")
	fmt.Println(err)
	pd, err := time.ParseDuration("1h15m30.5s")
	fmt.Println(pd, err, pd.Seconds())

	scores := map[string][]int{"ann": {90, 85}, "ben": {70}, "cy": {88, 92, 79}}
	type avg struct {
		name string
		v    float64
	}
	var avgs []avg
	for k, s := range scores {
		sum := 0
		for _, x := range s {
			sum += x
		}
		avgs = append(avgs, avg{k, float64(sum) / float64(len(s))})
	}
	sort.Slice(avgs, func(i, j int) bool { return avgs[i].v > avgs[j].v })
	fmt.Printf("%v %+v\n", avgs, avgs[0])
	arr := [5]int{1, 2, 3}
	sl := arr[1:3:4]
	sl = append(sl, 10)
	sl = append(sl, 20)
	sl[0] = 99
	fmt.Println(arr, sl, len(sl), cap(sl))
}
