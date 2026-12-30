package plain

import (
	"os"
	"path/filepath"
	"strings"
	"testing"
)

func TestProgramReads(t *testing.T) {
	for _, tc := range []struct {
		body        string
		want, avoid []string
	}{
		{"input/questions", []string{"print!(", ".flush()", "scan_line(", "scan_uint("}, []string{"pub fn", "Failure", "Context", "write_bytes", "out_of_range", "expected integer", "n: usize", "count:", "text.clone()", "let (_,"}},
		{"collections/positions", []string{"for i in 0..size", "seen.contains_key(", "positions.push(0)", "let first = &items[0]"}, []string{"pub fn", "key1", "value2", "as_str()", "map_or_else", "while i"}},
	} {
		data, err := os.ReadFile(filepath.Join("../cmd/go2rust/testdata/plain", tc.body, "main.go"))
		if err != nil {
			t.Fatal(err)
		}
		p := checked(t, string(data))
		out := Emit(p)
		if len(out.Refusals) != 0 {
			t.Fatal(out.Refusals)
		}
		s := out.Files[0].Rust
		for _, w := range tc.want {
			if !strings.Contains(s, w) {
				t.Errorf("missing %q", w)
			}
		}
		for _, w := range tc.avoid {
			if strings.Contains(s, w) {
				t.Errorf("unneeded %q", w)
			}
		}
	}
}
