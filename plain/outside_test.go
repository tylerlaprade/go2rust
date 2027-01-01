package plain

import (
	"go/importer"
	"go/types"
	"strings"
	"testing"
)

func TestAFieldIsPublicOnlyWhereAnotherPackageSetsIt(t *testing.T) {
	const store = `package store
type Room struct { Name string; N int }
func New() *Room { return &Room{"a", 1} }
func (r *Room) Rename(s string) { r.Name = s }
`
	const open, closed = "pub name: RefCell<String>,", "{ name: RefCell<String>,"
	for body, want := range map[string]string{
		`r := store.New(); q := r; q.Rename("b"); fmt.Println(r.Name)`:                           closed,
		`r := store.New(); q := r; q.Name = "b"; fmt.Println(r.Name)`:                            open,
		`r := store.New(); q := r; q.Name += "b"; fmt.Println(r.Name)`:                           open,
		`r := &store.Room{"z", 2}; q := r; q.Rename("b"); fmt.Println(r.Name, store.New().N)`:    open,
		`r := &store.Room{Name: "z"}; q := r; q.Rename("b"); fmt.Println(r.Name, store.New().N)`: open,
	} {
		own := checked(t, store)
		program := checkedWith(t, types.Config{Importer: withPackage{importer.Default(), own.Types}}, "package main\nimport (\"fmt\"; \"store\")\nfunc main() { "+body+" }\n")
		out := Emit(own, program)
		if len(out.Refusals) > 0 {
			t.Errorf("%s: %v", body, out.Refusals)
			continue
		}
		var text string
		for _, f := range out.Files {
			text += f.Rust
		}
		text = onOneLine(text)
		if !strings.Contains(text, want) || !strings.Contains(text, "pub fn name(&self) -> String") {
			t.Errorf("%s lacks %q:\n%s", body, want, text)
		}
	}
}
