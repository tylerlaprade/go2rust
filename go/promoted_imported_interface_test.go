package main

import (
	"path/filepath"
	"strings"
	"testing"
)

// ByAge struct{ People } implements sort.Interface with Len and Swap
// promoted from People: its impl forwards them to the struct's forwarders
// (#645).
func TestPromotedMethodsImplementImportedInterface(t *testing.T) {
	dir := generateSourceIoProject(t, "example.com/promoted-sort", `package main

import (
	"fmt"
	"sort"
)

type People []string

func (p People) Len() int      { return len(p) }
func (p People) Swap(i, j int) { p[i], p[j] = p[j], p[i] }

type ByName struct{ People }

func (b ByName) Less(i, j int) bool { return b.People[i] < b.People[j] }

func main() {
	ps := People{"b", "a"}
	sort.Sort(ByName{ps})
	fmt.Println(ps[0])
}
`)
	rust := mustReadFile(t, filepath.Join(dir, "main.rs"))
	for _, want := range []string{
		"impl sort::r#mod::Interface for ByName {",
		"ByName::len(self)",
		"ByName::swap(self, i, j)",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("expected %q in:\n%s", want, rust)
		}
	}
}
