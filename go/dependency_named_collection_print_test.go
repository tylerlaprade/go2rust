package main

import (
	"strings"
	"testing"
)

// sort.IntSlice of a package translated from source prints from an
// interface through its Display, as a defined slice of the program's own
// does (#582).
func TestDependencyNamedCollectionPrintsFromAnInterface(t *testing.T) {
	rust := transpileTypedConcurrentRegressionWithMapping(t, `package main

import (
	"fmt"
	"sort"
)

func main() {
	var a any = sort.IntSlice{3, 1}
	fmt.Println(a)
}
`, map[string]string{"sort": "sort"})

	if !strings.Contains(rust, "downcast_ref::<sort::IntSlice>()") {
		t.Fatalf("format_any should have a case for sort.IntSlice:\n%s", rust)
	}
}
