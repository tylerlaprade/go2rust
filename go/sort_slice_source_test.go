package main

import (
	"path/filepath"
	"strings"
	"testing"
)

// sort.Slice and sort.SliceStable run Go's pdqsort_func and stable_func,
// translated from source, with a swap of the program's slice, so equal
// elements come out in Go's order and a large slice sorts in n log n;
// sort.SliceIsSorted is Go's loop, as Go's reads the slice through
// reflectlite.
func TestSortSliceRunsGosSortsFromSource(t *testing.T) {
	dir := generateSourceIoProject(t, "example.com/sort-slice", `package main

import (
	"fmt"
	"sort"
)

func main() {
	xs := []int{3, 1, 2}
	sort.Slice(xs, func(i, j int) bool { return xs[i] < xs[j] })
	sort.SliceStable(xs, func(i, j int) bool { return xs[i] > xs[j] })
	fmt.Println(xs, sort.SliceIsSorted(xs, func(i, j int) bool { return xs[i] > xs[j] }))
}
`)
	rust := mustReadFile(t, filepath.Join(dir, "main.rs"))
	for _, want := range []string{
		"::sort::pdqsort_func(__sort_data, ",
		"::sort::stable_func(__sort_data, ",
		"::sort::lessSwap { less: __sort_less, swap: __sort_swap }",
		"__sort_values.swap(__sort_i, __sort_j);",
		"(usize::BITS - __sort_len.leading_zeros())",
		"sort.SliceIsSorted less function is nil",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("expected %q in:\n%s", want, rust)
		}
	}
	if strings.Contains(rust, "slice_is_sorted(") {
		t.Fatalf("sort.SliceIsSorted should not call Go's, which reads the slice through reflectlite:\n%s", rust)
	}
}
