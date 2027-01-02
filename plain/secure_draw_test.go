package plain

import (
	"strings"
	"testing"
)

func TestSecureDraw(t *testing.T) {
	const start = `package main
import(r "crypto/rand"; b "math/big")
func draw(max int64)int64{`
	const checkedDraw = `v,err:=r.Int(r.Reader,b.NewInt(max));if err!=nil{panic(err)};`
	const end = `};func main(){println(draw(1))}`
	for _, tc := range []struct {
		name, body string
		ok         bool
	}{
		{"one", checkedDraw + `return v.Int64()`, true},
		{"twice", checkedDraw + `return v.Int64()+v.Int64()`, true},
		{"another reader", `v,err:=r.Int(nil,b.NewInt(max));if err!=nil{panic(err)};return v.Int64()`, false},
		{"carry on", `v,err:=r.Int(r.Reader,b.NewInt(max));if err!=nil{return 0};return v.Int64()`, false},
		{"unchecked", `v,_:=r.Int(r.Reader,b.NewInt(max));return v.Int64()`, false},
		{"saved bound", `m:=b.NewInt(max);v,err:=r.Int(r.Reader,m);if err!=nil{panic(err)};return v.Int64()`, true},
		{"mutated bound", `m:=b.NewInt(max);m.SetInt64(3);v,err:=r.Int(r.Reader,m);if err!=nil{panic(err)};return v.Int64()`, false},
		{"mutated", checkedDraw + `v.SetInt64(max);return v.Int64()`, false},
		{"copied", checkedDraw + `w:=v;return w.Int64()`, false},
		{"on failure", `v,err:=r.Int(r.Reader,b.NewInt(max));if err!=nil{return v.Int64()};return 0`, false},
		{"reader changed", `r.Reader=nil;` + checkedDraw + `return v.Int64()`, false},
	} {
		t.Run(tc.name, func(t *testing.T) {
			out := Emit(checked(t, start+tc.body+end))
			if !tc.ok {
				if len(out.Refusals) == 0 {
					t.Errorf("accepted %s", tc.body)
				}
				return
			}
			if len(out.Refusals) != 0 {
				t.Fatal(out.Refusals)
			}
			if rust := rendered(out); strings.Count(out.Files[0].Rust, "random_below(") != 1 || !strings.Contains(rust, "i64 = max;") || !strings.Contains(rust, "getrandom::u64()?") || strings.Contains(rust, "fastrand") {
				t.Error(rust)
			}
		})
	}
}

func TestWideIndexes(t *testing.T) {
	for _, kind := range []string{"int64", "uint64"} {
		out := Emit(checked(t, `package main
type index `+kind+`
func at(i index)int{a:=[]int{3};a[i]++;return a[i]}
func main(){println(at(0))}`))
		if len(out.Refusals) > 0 {
			t.Error(out.Refusals)
			continue
		}
		if code := rendered(out); !strings.Contains(code, "a[i as usize]") {
			t.Error(code)
		}
	}
}

func TestDrawKeepsTheWholeRange(t *testing.T) {
	const setup = `
mod getrandom {
    use std::sync::atomic::{AtomicUsize, Ordering};
    pub type Error = ();
    pub static CALLS: AtomicUsize = AtomicUsize::new(0);
    pub fn u64() -> Result<u64, Error> {
        let draws = [0, u64::MAX, 0, 3, 2, u64::MAX, i64::MAX as u64, i64::MAX as u64 - 1];
        draws.get(CALLS.fetch_add(1, Ordering::Relaxed)).copied().ok_or(())
    }
}
mod helpers {
    use super::getrandom;
`
	const checks = `
}
fn main() {
    use helpers::random_below;
    for bad in [0, -1, i64::MIN] {
        assert!(std::panic::catch_unwind(|| random_below(bad)).is_err());
    }
    assert_eq!(random_below(1), Ok(0));
    assert_eq!(getrandom::CALLS.load(std::sync::atomic::Ordering::Relaxed), 1);
    assert_eq!(random_below(2), Ok(1));
    assert_eq!(random_below(3), Ok(0));
    assert_eq!(random_below(3), Ok(2));
    assert_eq!(random_below(1 << 62), Ok((1 << 62) - 1));
    assert_eq!(random_below(i64::MAX), Ok(i64::MAX - 1));
    assert_eq!(random_below(2), Err(()));
    assert_eq!(random_below(1), Err(()));
    println!("done");
}
`
	if text := runRust(t, setup+randomBelow+checks); !strings.HasSuffix(text, "done\n") {
		t.Fatal(text)
	}
}
