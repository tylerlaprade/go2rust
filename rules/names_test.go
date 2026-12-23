package rules

import (
	"strings"
	"testing"
)

func TestTrailingUnderscoresKeepNamesApart(t *testing.T) {
	for _, name := range []struct{ goName, rust, hiding string }{
		{"x", "x", "x__"},
		{"_x", "_x", "_x__"},
		{"x_", "x___", "x____"},
		{"x__", "x_____", "x______"},
		{"v", "v", "v__"},
		{"v_", "v___", "v____"},
		{"this_", "this___", "this____"},
		{"__", "_____", "______"},
		{"clone", "clone_", "clone__"},
		{"clone_", "clone___", "clone____"},
		{"self", "self_", "self__"},
		{"self_", "self___", "self____"},
		{"match", "r#match", "match__"},
		{"match_", "match___", "match____"},
	} {
		if got := ident(name.goName); got != name.rust {
			t.Errorf("ident(%q) = %q, want %q", name.goName, got, name.rust)
		}
		if got := hidingName(name.goName); got != name.hiding {
			t.Errorf("hidingName(%q) = %q, want %q", name.goName, got, name.hiding)
		}
	}
	if got := ident("_"); got != "_" {
		t.Errorf("ident(%q) = %q, want %q", "_", got, "_")
	}
}

func TestHidingLocalIsNotTheClosureParameter(t *testing.T) {
	rust := emitTypes(t, `package p
const v = 3
type box struct{ width int }
func (b *box) copy(v box) { b.width = v.width }
`)
	if want := "with_mut(|v_| v_.width = v__.width)"; !strings.Contains(rust, want) {
		t.Fatalf("missing %q in:\n%s", want, rust)
	}
}
