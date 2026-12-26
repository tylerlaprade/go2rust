package main

import (
	"fmt"
	"math"
	"strings"
	"time"

	"github.com/google/go-cmp/cmp"
	"github.com/google/go-cmp/cmp/cmpopts"
)

type inner struct {
	Tags []string
	when time.Time
}

type outer struct {
	Name  string
	Score float64
	In    *inner
	M     map[string]int
	Any   any
}

type lower string

func (l lower) Equal(o lower) bool { return strings.EqualFold(string(l), string(o)) }

type reporter struct {
	path cmp.Path
	diff []string
}

func (r *reporter) PushStep(s cmp.PathStep) { r.path = append(r.path, s) }

func (r *reporter) PopStep() { r.path = r.path[:len(r.path)-1] }

func (r *reporter) Report(result cmp.Result) {
	if !result.Equal() {
		a, b := r.path.Last().Values()
		r.diff = append(r.diff, fmt.Sprintf("%#v: %v %v", r.path, a, b))
	}
}

func main() {
	a := outer{"a", 1, &inner{[]string{"x", "y"}, time.Unix(1, 0)}, map[string]int{"a": 1, "b": 2}, 1}
	b := outer{"b", 1.0001, &inner{[]string{"y", "x", "z"}, time.Unix(1, 0)}, map[string]int{"a": 1, "c": 3}, "1"}
	exported := cmp.AllowUnexported(inner{})
	d := cmp.Diff(a, b, exported)
	fmt.Print(strings.ReplaceAll(d, "\u00a0", " "))
	fmt.Println(cmp.Equal(a, a, exported), cmp.Equal(a, b, exported))
	loose := cmp.Options{exported, cmpopts.EquateApprox(0, 0.01), cmpopts.SortSlices(func(x, y string) bool { return x < y }), cmpopts.IgnoreFields(outer{}, "Name", "Any")}
	fmt.Print(strings.ReplaceAll(cmp.Diff(a, b, loose), "\u00a0", " "))
	fmt.Println(cmp.Equal(lower("A"), lower("a")), cmp.Equal(math.NaN(), math.NaN()), cmp.Equal(math.NaN(), math.NaN(), cmpopts.EquateNaNs()), cmp.Equal([]int(nil), []int{}), cmp.Equal([]int(nil), []int{}, cmpopts.EquateEmpty()))
	round := cmp.Transformer("round", func(f float64) int { return int(f + 0.5) })
	fmt.Println(cmp.Equal([]float64{1.2, 2.6}, []float64{0.9, 3}, round))
	r := &reporter{}
	cmp.Equal(a, b, exported, cmp.Reporter(r))
	fmt.Println(strings.Join(r.diff, "\n"))
	fmt.Print(strings.ReplaceAll(cmp.Diff("line one\nline two\nline three\n", "line one\nline 2\nline three\n"), "\u00a0", " "))
	defer func() { fmt.Println(strings.SplitN(fmt.Sprint(recover()), "\n", 2)[0]) }()
	cmp.Equal(a, b)
}
