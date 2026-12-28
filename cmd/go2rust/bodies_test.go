package main

import (
	"os"
	"path/filepath"
	"slices"
	"strings"
	"testing"

	"golang.org/x/tools/txtar"
)

const (
	withAPlainVersion = `
-- fast/declared.go --
//go:build !noasm

package fast

func Sum(of []int) int
-- fast/sum.s --
TEXT ·Sum(SB), $0-32
	RET
-- fast/plain.go --
//go:build noasm

package fast

func Sum(of []int) (sum int) {
	for _, n := range of {
		sum += n
	}
	return sum
}
`
	withoutAPlainVersion = `
-- only/declared.go --
package only

func Twice(n int) int

func calledFromAssembly(n int) int {
	return Twice(n)
}

func Thrice(n int) int { return 3 * n }
-- only/twice.s --
TEXT ·Twice(SB), $0-16
	RET
`
	forOtherProcessors = `
-- search/search.go --
package search

import "math/bits"

const Width = bits.UintSize

var Registered []string

func Find(in []int, n int) int { return find(in, n) }
-- search/find_amd64.go --
package search

func find(in []int, n int) int
-- search/find_amd64.s --
TEXT ·find(SB), $0-40
	RET
-- search/find_other.go --
//go:build !amd64

package search

func find(in []int, of int) (at int) {
	for i, m := range in {
		if m == of {
			return i
		}
	}
	return -1
}
-- search/kind_amd64.go --
package search

const Kind = "amd64"
-- search/kind_other.go --
//go:build !amd64

package search

const Kind = "other"
`
	choosesByTag = `
-- which/usual.go --
//go:build !noasm

package which

const Files = "usual"
-- which/plain.go --
//go:build noasm

package which

const Files = "plain"
`
)

func TestFunctionsWithoutAGoBody(t *testing.T) {
	const module = "-- go.mod --\nmodule program\n\ngo 1.27\n-- main.go --\npackage main\n\n"
	for _, test := range []struct {
		name, program string
		withoutTag    bool
		plainGo       []string
		otherFiles    []string
		stopsAt       string
		translatedTo  map[string]string
	}{
		{
			name:         "a package with a plain Go version",
			program:      module + "import (\n\t\"program/fast\"\n\t\"program/which\"\n)\n\nfunc main() { println(fast.Sum([]int{1, 2}), which.Files) }" + withAPlainVersion + choosesByTag,
			plainGo:      []string{"program/fast", "program/which"},
			translatedTo: map[string]string{"program_which": `"plain"`},
		},
		{
			name:       "a plain Go version the user does not want",
			program:    module + "import \"program/fast\"\n\nfunc main() { println(fast.Sum([]int{1, 2})) }" + withAPlainVersion,
			withoutTag: true,
			stopsAt:    "\n\tprogram/fast.Sum",
		},
		{
			name:    "a plain Go version that does not compile",
			program: module + "import \"program/fast\"\n\nfunc main() { println(fast.Sum([]int{1, 2})) }" + withAPlainVersion + "-- fast/broken.go --\n//go:build noasm\n\npackage fast\n\nvar lost = missing\n",
			stopsAt: "the Go that replaces the assembly of program/fast does not compile for linux/amd64: ",
		},
		{
			name:         "no assembly",
			program:      module + "import \"program/which\"\n\nfunc main() { println(which.Files) }" + choosesByTag,
			translatedTo: map[string]string{"program_which": `"usual"`},
		},
		{
			name:         "assembly without a plain Go version beside a choice by tag",
			program:      module + "import (\n\t\"program/only\"\n\t\"program/which\"\n)\n\nfunc main() { println(only.Thrice(2), which.Files) }" + withoutAPlainVersion + choosesByTag,
			translatedTo: map[string]string{"program_which": `"usual"`, "program_only": `unreachable!("program/only.Twice has no Go body")`},
		},
		{
			name:    "a call of a function that only assembly has",
			program: module + "import \"program/only\"\n\nfunc main() { println(only.Twice(2)) }" + withoutAPlainVersion,
			stopsAt: "\n\tprogram/only.Twice",
		},
		{
			name:         "Go code for other processors",
			program:      module + "import \"program/search\"\n\nfunc main() { println(search.Find([]int{4, 5}, 5), search.Width, search.Kind) }" + forOtherProcessors,
			otherFiles:   []string{"program/search"},
			translatedTo: map[string]string{"program_search/find_other": "of: isize", "program_search/kind_amd64": `"amd64"`},
		},
		{
			name:       "Go code for other processors that the user does not want",
			program:    module + "import \"program/search\"\n\nfunc main() { println(search.Find([]int{4, 5}, 5)) }" + forOtherProcessors,
			withoutTag: true,
			stopsAt:    "\n\tprogram/search.find",
		},
		{
			name:    "a constant beside the assembly",
			program: module + "import \"program/search\"\n\nfunc main() { println(search.Find([]int{4, 5}, 5)) }" + strings.NewReplacer("func find(in []int, n int) int\n-- search/find_amd64.s", "const Page = 4096\n\nfunc find(in []int, n int) int\n-- search/find_amd64.s", "func find(in []int, of int)", "const Page = 16384\n\nfunc find(in []int, of int)").Replace(forOtherProcessors),
			stopsAt: "\n\tprogram/search.find",
		},
		{
			name:    "an init beside the assembly",
			program: module + "import \"program/search\"\n\nfunc main() { println(search.Find([]int{4, 5}, 5)) }" + strings.Replace(forOtherProcessors, "func find(in []int, n int) int\n-- search/find_amd64.s", "func init() { Registered = append(Registered, \"find\") }\n\nfunc find(in []int, n int) int\n-- search/find_amd64.s", 1),
			stopsAt: "\n\tprogram/search.find",
		},
		{
			name:    "an init beside the Go code for other processors",
			program: module + "import \"program/search\"\n\nfunc main() { println(search.Find([]int{4, 5}, 5)) }" + strings.Replace(forOtherProcessors, "func find(in []int, of int)", "func init() { Registered = append(Registered, \"plain\") }\n\nfunc find(in []int, of int)", 1),
			stopsAt: "\n\tprogram/search.find",
		},
		{
			name:    "another function beside the Go code for other processors",
			program: module + "import \"program/search\"\n\nfunc main() { println(search.Find([]int{4, 5}, 5)) }" + strings.Replace(forOtherProcessors, "func find(in []int, of int)", "func Fast() bool { return false }\n\nfunc find(in []int, of int)", 1),
			stopsAt: "\n\tprogram/search.find",
		},
		{
			name:    "Go code for other processors with another type of result",
			program: module + "import \"program/search\"\n\nfunc main() { println(search.Find([]int{4, 5}, 5)) }" + strings.NewReplacer("func find(in []int, of int)", "func find(in []int, of int)", "(at int) {", "(at int32) {", "return i\n", "return int32(i)\n").Replace(forOtherProcessors),
			stopsAt: "\n\tprogram/search.find",
		},
		{
			name:    "Go code for other processors with an import of its own",
			program: module + "import \"program/search\"\n\nfunc main() { println(search.Find([]int{4, 5}, 5)) }" + strings.Replace(forOtherProcessors, "func find(in []int, of int)", "import \"strconv\"\n\nvar _ = strconv.IntSize\n\nfunc find(in []int, of int)", 1),
			stopsAt: "\n\tprogram/search.find",
		},
		{
			name:    "assembly whose file imports a package for its init",
			program: module + "import \"program/search\"\n\nfunc main() { println(search.Find([]int{4, 5}, 5)) }" + strings.Replace(forOtherProcessors, "func find(in []int, n int) int\n-- search/find_amd64.s", "import _ \"embed\"\n\nfunc find(in []int, n int) int\n-- search/find_amd64.s", 1),
			stopsAt: "\n\tprogram/search.find",
		},
		{
			name:         "a link to a function of math/big that its assembly has a Go version of",
			program:      module + "import (\n\t\"math/big\"\n\t_ \"unsafe\"\n)\n\n//go:linkname shift math/big.shlVU\nfunc shift(z, x []big.Word, s uint) big.Word\n\nfunc main() { println(shift(make([]big.Word, 1), []big.Word{3}, 63)) }\n-- empty.s --\n",
			translatedTo: map[string]string{"go_math_big/arith_decl": "lshVU_g(", "main_go": "shlVU("},
		},
		{
			name:    "a link to a runtime function that the runtime library does not have",
			program: module + "import _ \"unsafe\"\n\n//go:linkname unknown runtime.unknown\nfunc unknown() int\n\nfunc main() { println(unknown()) }\n-- empty.s --\n",
			stopsAt: "\n\tprogram.unknown, which links to runtime.unknown",
		},
		{
			name:    "a link to a runtime variable that the runtime library does not have",
			program: module + "import _ \"unsafe\"\n\n//go:linkname unknown runtime.unknown\nvar unknown int\n\nfunc main() { println(unknown) }\n",
			stopsAt: "\n\tprogram.unknown, which links to runtime.unknown",
		},
		{
			name:         "a link to one of the runtime's map functions",
			program:      module + "import \"unsafe\"\n\n//go:linkname assign runtime.mapassign_fast64\nfunc assign(typ, m unsafe.Pointer, key uint64) unsafe.Pointer\n\nfunc main() { println(assign != nil) }\n-- empty.s --\n",
			translatedTo: map[string]string{"main_go": "gort::native::runtime::mapassign_fast64("},
		},
	} {
		t.Run(test.name, func(t *testing.T) {
			src, out := t.TempDir(), t.TempDir()
			for _, f := range txtar.Parse([]byte(test.program)).Files {
				path := filepath.Join(src, filepath.FromSlash(f.Name))
				if err := os.MkdirAll(filepath.Dir(path), 0o755); err != nil {
					t.Fatal(err)
				}
				if err := os.WriteFile(path, f.Data, 0o644); err != nil {
					t.Fatal(err)
				}
			}
			cache := t.TempDir()
			err := run(src, out, "", cache, []string{"linux/amd64"}, !test.withoutTag)
			if test.stopsAt != "" {
				if err == nil || !strings.Contains(err.Error(), test.stopsAt) {
					t.Fatalf("got the error %v, want it to name%s", err, test.stopsAt)
				}
				return
			}
			if err != nil {
				t.Fatal(err)
			}
			translators, _, err := planForTargets(src, "", cache, []string{"linux/amd64"}, !test.withoutTag)
			if err != nil {
				t.Fatal(err)
			}
			if got := translators[0].plainGo; !slices.Equal(got, test.plainGo) {
				t.Errorf("plain Go for %q, want %q", got, test.plainGo)
			}
			if got := translators[0].otherProcessors; !slices.Equal(got, test.otherFiles) {
				t.Errorf("code for other processors for %q, want %q", got, test.otherFiles)
			}
			for crate, want := range test.translatedTo {
				if text := translationOf(t, cache, crate) + translationOf(t, out, crate); !strings.Contains(text, want) {
					t.Errorf("%s has no %s:\n%s", crate, want, text)
				}
			}
		})
	}
}
