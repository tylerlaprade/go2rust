package main

import (
	"strings"
	"testing"
)

// crc32.Table{1, 2} of a package translated from source is its newtype
// over the array, which a variable and a parameter hold in their cells, as
// they do a defined array of the program's own (#587).
func TestDependencyDefinedArrayLiteralIsItsNewtype(t *testing.T) {
	rust := transpileTypedConcurrentRegressionWithMapping(t, `package main

import "hash/crc32"

func main() {
	table := crc32.Table{1, 2}
	_ = crc32.Checksum(nil, &table)
}
`, map[string]string{"hash/crc32": "crc32"})

	if !strings.Contains(rust, "let mut table = Arc::new(GoCell::new(Some(crc32::Table(Arc::new(GoCell::new(Some([1 as u32, 2 as u32") {
		t.Fatalf("crc32.Table{1, 2} should be the newtype over the array in the variable's cell:\n%s", rust)
	}
}
