package plain

import (
	"runtime/debug"
	"testing"
)

func TestRecursiveSlice(t *testing.T) {
	defer debug.SetMaxStack(debug.SetMaxStack(2 << 20))
	for _, source := range []string{
		"type list []list; func main() { var x list; _ = x == nil }",
		"type tree struct { children []tree }; func main() { var x tree; _ = x.children == nil }",
		"type table map[string]table; var x = table{}; func main() {}",
		"type list []list; type field struct { x list }; func main() {}",
	} {
		out := Emit(checked(t, "package main; "+source))
		if len(out.Refusals) == 0 {
			t.Errorf("accepted %s", source)
		}
	}
}

func TestRecursiveTypeStillReachesLaterFields(t *testing.T) {
	p := checked(t, "package main; type leaf struct{}; type tree struct { children []tree; last *leaf }")
	tree := p.Types.Scope().Lookup("tree").Type()
	leaf := p.Types.Scope().Lookup("leaf").Type()
	if !leadsToType(tree, leaf) {
		t.Fatal("the first field hid the second")
	}
}
