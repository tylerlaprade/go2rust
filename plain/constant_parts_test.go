package plain

import (
	"strings"
	"testing"
)

func TestConstantsAreWrittenAsTheGoHasThem(t *testing.T) {
	out := Emit(checked(t, `package main
import ("fmt"; "os")
const (
	limit = 60
	half = limit / 2
	dot = '.'
	low uint8 = 1<<3 - 1
	most = 1<<63 - 1
	code = 3
	text = "x"
)
type level int
func narrow(n int64, b byte) int64 { b += limit; return n + half + int64(b) }
func main() {
	list := make([]int, limit*2)
	list[half-1] = half + 1
	fmt.Println(list[0], limit, half > limit, text+"!", narrow(1, low), dot, most, uint8(^low), limit*1.5 == 90)
	os.Exit(code)
}`))
	if len(out.Refusals) != 0 {
		t.Fatal(out.Refusals)
	}
	rust := unmarked(out.Files[0].Rust)
	for _, want := range []string{
		"const HALF: isize = LIMIT / 2;",
		"const DOT: i32 = '.' as i32;",
		"const LOW: u8 = (1 << 3) - 1;",
		"const MOST: isize = 9223372036854775807;",
		"b += LIMIT as u8",
		"n + HALF as i64",
		"[0; (LIMIT * 2) as usize]",
		"list[(HALF - 1) as usize] = HALF + 1",
		"{LIMIT} false {TEXT}! ",
		"std::process::exit(CODE as i32)",
	} {
		if !strings.Contains(rust, want) {
			t.Errorf("no %q in\n%s", want, rust)
		}
	}
}
