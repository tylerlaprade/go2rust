// Numbers and small games: iota with skips, bit flags with a String,
// integer wrapping and conversions, math and bits, comparable structs and
// arrays as map keys, a game of life on a torus, a goto, and os.Exit.
package main

import (
	"fmt"
	"math"
	"math/bits"
	"os"
	"strings"
)

type Weekday int

const (
	Sunday Weekday = iota
	Monday
	Tuesday
	_
	Thursday
	Friday = iota * 10
	Saturday
)

type Flags uint8

const (
	FlagRead Flags = 1 << iota
	FlagWrite
	FlagExec
	FlagAll = FlagRead | FlagWrite | FlagExec
)

func (f Flags) String() string {
	var parts []string
	for i, name := range []string{"r", "w", "x"} {
		if f&(1<<i) != 0 {
			parts = append(parts, name)
		}
	}
	if len(parts) == 0 {
		return "-"
	}
	return strings.Join(parts, "")
}

type Coord [2]int

type Cell struct {
	At    Coord
	Alive bool
}

func step(board map[Coord]bool, w, h int) map[Coord]bool {
	next := map[Coord]bool{}
	for y := 0; y < h; y++ {
		for x := 0; x < w; x++ {
			n := 0
			for dy := -1; dy <= 1; dy++ {
				for dx := -1; dx <= 1; dx++ {
					if (dx != 0 || dy != 0) && board[Coord{(x + dx + w) % w, (y + dy + h) % h}] {
						n++
					}
				}
			}
			c := Coord{x, y}
			if n == 3 || (n == 2 && board[c]) {
				next[c] = true
			}
		}
	}
	return next
}

func render(board map[Coord]bool, w, h int) string {
	var sb strings.Builder
	for y := 0; y < h; y++ {
		for x := 0; x < w; x++ {
			if board[Coord{x, y}] {
				sb.WriteByte('#')
			} else {
				sb.WriteByte('.')
			}
		}
		sb.WriteByte('\n')
	}
	return sb.String()
}

func find(grid [][]int, target int) (int, int) {
	for i := range grid {
		for j := range grid[i] {
			if grid[i][j] == target {
				goto found
			}
			continue
		found:
			return i, j
		}
	}
	return -1, -1
}

func main() {
	fmt.Println(Sunday, Monday, Tuesday, Thursday, Friday, Saturday)
	var f Flags = FlagRead | FlagExec
	fmt.Println(f, FlagAll, Flags(0), f&^FlagRead, f^FlagAll, FlagWrite<<1 == FlagExec)

	var i8 int8 = 127
	i8++
	var u8 uint8 = 0
	u8--
	var u32 uint32 = 1 << 31
	u32 *= 2
	fmt.Println(i8, u8, u32, -7/2, -7%2, 7%-2, 1<<62>>61)
	x := 300
	big, neg, pos := 70000, -3.9, 3.9
	fmt.Println(byte(x), int8(x), uint16(big), int(neg), int(pos), uint(math.MaxUint32)+1)
	sh := uint(70)
	fmt.Println(1<<sh == 0, int64(-1)>>sh, uint64(1)<<(sh-10))
	fmt.Println(bits.OnesCount(255), bits.LeadingZeros64(1), bits.TrailingZeros(8), bits.Reverse8(1), bits.Len(1023))
	nan := math.NaN()
	fmt.Println(nan == nan, math.IsNaN(nan), math.Inf(1) > math.MaxFloat64, -math.Inf(1), math.Sqrt(-1), 0.1+0.2, float32(0.1))
	fmt.Println(math.Floor(-2.5), math.Round(-2.5), math.Trunc(2.7), math.Mod(7, -3), math.Pow(2, 0.5), math.Abs(-0.0), math.Hypot(3, 4))
	fmt.Printf("%.3f %v %v %v\n", math.Pi, math.MaxInt64, math.MinInt64, uint64(math.MaxUint64))

	type pair struct {
		a int
		b string
	}
	p1, p2 := pair{1, "x"}, pair{1, "x"}
	arr1, arr2 := [3]int{1, 2, 3}, [3]int{1, 2, 3}
	fmt.Println(p1 == p2, arr1 == arr2, Cell{Coord{1, 2}, true} == Cell{Coord{1, 2}, true}, Coord{1, 2} != Coord{2, 1})
	seen := map[[3]int]string{arr1: "first"}
	seen[[3]int{3, 2, 1}] = "rev"
	fmt.Println(seen[arr2], len(seen), seen)
	pm := map[pair]int{{1, "a"}: 1, {0, "b"}: 2}
	fmt.Println(pm[pair{0, "b"}], pm)

	board := map[Coord]bool{{1, 0}: true, {2, 1}: true, {0, 2}: true, {1, 2}: true, {2, 2}: true}
	for gen := 0; gen < 4; gen++ {
		board = step(board, 5, 5)
	}
	fmt.Print(render(board, 5, 5))
	fmt.Println(find([][]int{{1, 2}, {3, 4}}, 4))
	fmt.Println(find([][]int{{1}}, 9))
	c := complex(3, 4)
	fmt.Println(real(c), imag(c), c*c, c == complex(3, 4))
	defer fmt.Println("deferred before exit? no")
	if len(os.Args) > 5 {
		return
	}
	fmt.Fprintln(os.Stderr, "to stderr")
	os.Exit(3)
}
