package plain

import (
	"strings"
	"testing"
)

func TestAHeaderIsWrittenBeforeItsBody(t *testing.T) {
	for source, want := range map[string]string{
		`func first(all []string) string { if x := all[0]; x != "" { return x }; return "none" }`:                 "x.clone()\n",
		`func first(all []string) string { if x := all[0]; x == "" { return "none" } else { return x } }`:         "x.clone()\n",
		`func first(all []string) string { switch x := all[0]; len(x) { case 1: return x }; return "none" }`:      "x.clone()\n",
		`func first(all []string) string { switch x := all[0]; x { case "a", "b": return x + "!" }; return "n" }`: `x.clone() + "!"`,
	} {
		out := Emit(checked(t, "package main\nimport \"fmt\"\n"+source+"\nfunc main() { fmt.Println(first([]string{\"a\"})) }"))
		if len(out.Refusals) > 0 {
			t.Errorf("%s: %v", source, out.Refusals)
			continue
		}
		if got := strings.ReplaceAll(rendered(out), ";\n", "\n"); !strings.Contains(got, "let x = &all[0]") || !strings.Contains(got, want) {
			t.Errorf("%s should borrow x and then write %q:\n%s", source, want, got)
		}
	}
}
