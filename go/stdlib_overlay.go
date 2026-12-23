package main

import (
	"go/build"
	"os"
	"path/filepath"
	"regexp"
	"slices"
	"strings"
)

// The math package declares a few accelerators without a body, implemented
// in assembly on some architectures, and on those architectures sets
// haveArchFloor and the like to true. The generic Go path is complete: on an
// architecture without the assembly, a *_noasm.go file sets the constants to
// false and the package uses its own Go code. Assembly cannot be translated,
// so the package is loaded with each assembly-backed file replaced by the
// file the other architectures use.
//
// Each entry maps a file that the host architecture builds to the file that
// replaces its contents. An empty replacement leaves only the package
// clause: exp_amd64.go only reads CPU features for the assembly.
var stdlibNoAsmOverlays = map[string]map[string]string{
	"math": {
		"dim_asm.go":     "dim_noasm.go",
		"exp2_asm.go":    "exp2_noasm.go",
		"exp_asm.go":     "exp_noasm.go",
		"floor_asm.go":   "floor_noasm.go",
		"hypot_asm.go":   "hypot_noasm.go",
		"log_asm.go":     "log_stub.go",
		"modf_asm.go":    "modf_noasm.go",
		"exp_amd64.go":   "",
		"arith_s390x.go": "",
	},
	// internal/bytealg has the same shape: each *_native.go declares
	// assembly-backed functions, and the *_generic.go file other
	// architectures build has their Go code. index_amd64.go only picks
	// MaxLen from CPU features; without it MaxLen stays 0, as on an
	// architecture with no assembly Index, and strings and bytes use their
	// Go search instead.
	"internal/bytealg": {
		"compare_native.go":   "compare_generic.go",
		"count_native.go":     "count_generic.go",
		"index_native.go":     "index_generic.go",
		"indexbyte_native.go": "indexbyte_generic.go",
		"index_amd64.go":      "",
		"index_arm64.go":      "",
	},
	// hash/crc32 picks SSE4.2 or CLMUL assembly from CPU features on amd64
	// and arm64; crc32_otherarch.go is the file the other architectures
	// build, which says no assembly is available, so the tables of
	// crc32_generic.go compute every checksum.
	"hash/crc32": {
		"crc32_amd64.go": "crc32_otherarch.go",
		"crc32_arm64.go": "crc32_otherarch.go",
	},
	// crypto/internal/fips140/sha256 picks AVX2, SHA-NI or the other
	// architectures' assembly for its block function; sha256block_noasm.go
	// is the file an architecture without assembly builds, whose block is
	// the generic Go of sha256block.go.
	"crypto/internal/fips140/sha256": {
		"sha256block_amd64.go": "sha256block_noasm.go",
		"sha256block_arm64.go": "sha256block_noasm.go",
		"sha256block_s390x.go": "sha256block_noasm.go",
	},
	// math/big declares its arithmetic kernels without a body, in
	// assembly on most architectures, unless the math_big_pure_go tag
	// selects arith_decl_pure.go, which calls the Go versions in
	// arith.go. arith_amd64.go only reads CPU features for the assembly.
	"math/big": {
		"arith_decl.go":       "arith_decl_pure.go",
		"arith_decl_s390x.go": "",
		"arith_amd64.go":      "",
	},
	// internal/chacha8rand's block is assembly on amd64 and arm64, and
	// chacha8_generic.go's Go version of it views the [32]uint64 buffer as
	// [16][4]uint32 through unsafe.Pointer, which does not translate. The
	// file is left out and block is a hook (chacha8_block_hook.go; bridge
	// debt chacha8rand-block-hook).
	"internal/chacha8rand": {
		"chacha8_generic.go": "",
	},
	"crypto/internal/rand": {
		"rand_fips140v1.26.go": "rand_fips140v1.0.go",
	},
}

// stdlibOverlayTransforms rewrite a file the host architecture builds
// rather than replacing it with another file.
var stdlibOverlayTransforms = map[string]map[string]func([]byte) []byte{
	"internal/bytealg": {
		"bytealg.go": removeAssemblyOffsetConstants,
	},
	"internal/chacha8rand": {
		"chacha8.go": removeAssemblyOffsetConstants,
	},
	"compress/flate": {
		"huffman_bit_writer.go": copyHistogramsIntoLiteralFreq,
		"deflatefast.go":        makeHashTables,
		"level1.go":             keepHashTablesInSlices,
		"level2.go":             keepHashTablesInSlices,
		"level3.go":             keepHashTablesInSlices,
		"level4.go":             keepHashTablesInSlices,
		"level5.go":             keepHashTablesInSlices,
		"level6.go":             keepHashTablesInSlices,
	},
	"go/token": {
		"tree.go": keepFilesInASortedSlice,
	},
	"go/types": {
		"hash.go":     leaveOutTypeHashers,
		"literals.go": keepVarsInTheTrie,
		"trie.go":     keepVarsInTheTrie,
	},
	"internal/strconv": {
		"uscale.go": callBool2WithItsBasicType,
	},
	"iter": {
		"iter.go": namePullStates,
	},
	"math/rand/v2": {
		"rand.go": inlineGenericMethodIntoN,
	},
	"crypto/internal/constanttime": {
		"constant_time.go": spellOutBoolToUint8,
	},
	"crypto/internal/fips140only": {
		"fips140only.go": neverEnforceFIPS140Only,
	},
	"crypto/internal/rand": {
		"rand.go":                readSystemRandomness,
		"random_fips140v1.28.go": recognizeDefaultReaderByMethod,
	},
	"crypto/rand": {
		"rand.go": readSystemRandomness,
	},
}

var (
	assemblyOffsetConstants = regexp.MustCompile(`(?s)// Offsets into internal/cpu records for use in assembly\.\nconst \(.*?\n\)\n`)
	internalCPUImport       = regexp.MustCompile(`(?m)^\s*"internal/cpu"\n`)
	unsafeImport            = regexp.MustCompile(`(?m)^(\s*)"unsafe"$`)
)

// removeAssemblyOffsetConstants drops bytealg.go's constants that give the
// assembly field offsets into internal/cpu's records. Nothing in Go reads
// them, and without them the package no longer needs internal/cpu. The
// unsafe import stays for its //go:linkname directives.
func removeAssemblyOffsetConstants(source []byte) []byte {
	source = assemblyOffsetConstants.ReplaceAll(source, nil)
	source = internalCPUImport.ReplaceAll(source, nil)
	return unsafeImport.ReplaceAll(source, []byte(`${1}_ "unsafe"`))
}

var unnamedPullState = regexp.MustCompile(`(?s)\tvar pull (struct \{\n.*?\n\t\})\n`)

func namePullStates(source []byte) []byte {
	for _, state := range []struct{ declared, used string }{
		{"pullState[V any]", "pullState[V]"},
		{"pullState2[K, V any]", "pullState2[K, V]"},
	} {
		match := unnamedPullState.FindSubmatchIndex(source)
		if match == nil {
			return source
		}
		fields := string(source[match[2]:match[3]])
		source = slices.Concat(source[:match[0]], []byte("\tvar pull "+state.used+"\n"), source[match[1]:],
			[]byte("\ntype "+state.declared+" "+fields+"\n"))
	}
	return source
}

func copyHistogramsIntoLiteralFreq(source []byte) []byte {
	return []byte(strings.NewReplacer(
		"*(*[256]uint16)(w.literalFreq[:]) = t.litHist", "copy(w.literalFreq[:256], t.litHist[:])",
		"*(*[32]uint16)(w.literalFreq[256:]) = t.extraHist", "copy(w.literalFreq[256:], t.extraHist[:])",
	).Replace(string(source)))
}

var hashTableField = regexp.MustCompile(`(?m)^(\s+b?[tT]able\s+)\[\w+\](tableEntry\w*)$`)

func keepHashTablesInSlices(source []byte) []byte {
	return hashTableField.ReplaceAll(source, []byte("${1}[]${2}"))
}

func makeHashTables(source []byte) []byte {
	encoder := "fastGen: fastGen{cur: maxStoreBlockSize}}"
	withTables := func(level, tables string) []string {
		return []string{"&fastEncL" + level + "{" + encoder, "&fastEncL" + level + "{" + strings.TrimSuffix(encoder, "}") + ", " + tables + "}"}
	}
	return []byte(strings.NewReplacer(slices.Concat(
		withTables("1", "table: make([]tableEntry, tableSize)"),
		withTables("2", "table: make([]tableEntry, l2TableSize)"),
		withTables("3", "table: make([]tableEntryPrev, l3TableSize)"),
		withTables("4", "table: make([]tableEntry, tableSize), bTable: make([]tableEntry, tableSize)"),
		withTables("5", "table: make([]tableEntry, tableSize), bTable: make([]tableEntryPrev, tableSize)"),
		withTables("6", "table: make([]tableEntry, tableSize), bTable: make([]tableEntryPrev, tableSize)"),
	)...).Replace(string(source)))
}

var genericRandMethod = regexp.MustCompile(`(?s)func \(r \*Rand\) N\[Int intType\]\(n Int\) Int (\{\n.*?\n\})\n`)

func inlineGenericMethodIntoN(source []byte) []byte {
	method := genericRandMethod.FindSubmatch(source)
	if method == nil {
		return source
	}
	body := strings.ReplaceAll(string(method[1]), "r.", "globalRand.")
	return []byte(strings.NewReplacer(
		string(method[0]), "",
		"{\n\treturn globalRand.N(n)\n}", body,
	).Replace(string(source)))
}

func spellOutBoolToUint8(source []byte) []byte {
	return []byte(strings.Replace(string(source),
		`	panic("unreachable; must be intrinsicified")`,
		"	if b {\n\t\treturn 1\n\t}\n\treturn 0", 1))
}

var genericCallWithUnrounded = regexp.MustCompile(`bool2\[unrounded\](\(.*\))`)

func callBool2WithItsBasicType(source []byte) []byte {
	return genericCallWithUnrounded.ReplaceAll(source, []byte("unrounded(bool2[uint64]$1)"))
}

func keepFilesInASortedSlice([]byte) []byte {
	return []byte(`package token

import "fmt"

type tree struct {
	files []*File
}

type node struct {
	file *File
}

type key struct{ start, end int }

func (f *File) key() key {
	return key{f.base, f.base + f.size}
}

func compareKey(x, y key) int {
	switch {
	case x.end < y.start:
		return -1
	case y.end < x.start:
		return +1
	}
	return 0
}

func (t *tree) firstNotBefore(k key) int {
	low, high := 0, len(t.files)
	for low < high {
		middle := low + (high-low)/2
		if compareKey(t.files[middle].key(), k) < 0 {
			low = middle + 1
		} else {
			high = middle
		}
	}
	return low
}

func (t *tree) holds(index int, k key) bool {
	return index < len(t.files) && compareKey(t.files[index].key(), k) == 0
}

func (t *tree) locate(k key) (pos **node, parent *node) {
	var found *node
	if index := t.firstNotBefore(k); t.holds(index, k) {
		found = &node{file: t.files[index]}
	}
	return &found, nil
}

func (t *tree) all() func(yield func(*File) bool) {
	return func(yield func(*File) bool) {
		index := 0
		for index < len(t.files) {
			k := t.files[index].key()
			if !yield(t.files[index]) {
				return
			}
			index = t.firstNotBefore(k)
			if t.holds(index, k) {
				index++
			}
		}
	}
}

func (t *tree) add(file *File) {
	index := t.firstNotBefore(file.key())
	if t.holds(index, file.key()) {
		if prev := t.files[index]; prev != file {
			panic(fmt.Sprintf("file %s (%d-%d) overlaps with file %s (%d-%d)",
				prev.Name(), prev.Base(), prev.End(),
				file.Name(), file.Base(), file.End()))
		}
		return
	}
	t.files = append(t.files, nil)
	copy(t.files[index+1:], t.files[index:])
	t.files[index] = file
}

func (t *tree) delete(pos **node) {
	index := t.firstNotBefore((*pos).file.key())
	copy(t.files[index:], t.files[index+1:])
	t.files[len(t.files)-1] = nil
	t.files = t.files[:len(t.files)-1]
}
`)
}

func leaveOutTypeHashers([]byte) []byte {
	return []byte("package types\n")
}

var trieTypeParameter = regexp.MustCompile(`\bV\b`)

func keepVarsInTheTrie(source []byte) []byte {
	text := strings.NewReplacer("trie[V any]", "trie", "trie[V]", "trie", "trie[*Var]", "trie").Replace(string(source))
	return trieTypeParameter.ReplaceAll([]byte(text), []byte("*Var"))
}

func neverEnforceFIPS140Only([]byte) []byte {
	return []byte(`package fips140only

import "hash"

func Enforced() bool { return false }

func ApprovedHash(hash.Hash) bool { return false }
`)
}

func readSystemRandomness(source []byte) []byte {
	return []byte(strings.NewReplacer(
		`"crypto/internal/fips140/drbg"`, `"crypto/internal/sysrand"`,
		"= drbg.DefaultReader", "interface{ defaultReader() }",
		"drbg.Read(b)", "sysrand.Read(b)",
	).Replace(string(source)))
}

func recognizeDefaultReaderByMethod(source []byte) []byte {
	return []byte(strings.NewReplacer(
		"\t\"crypto/internal/fips140/drbg\"\n", "",
		"return drbg.IsDefaultReader(r)", "_, ok := r.(defaultReader)\n\treturn ok",
	).Replace(string(source)))
}

var goBuildConstraintLine = regexp.MustCompile(`(?m)^//go:build .*$`)

// stdlibNoAsmOverlay returns the overlay for packages.Config: for each
// standard-library file in stdlibNoAsmOverlays, the contents that replace it.
// A file the GOROOT does not have is left alone.
func stdlibNoAsmOverlay() map[string][]byte {
	goroot := build.Default.GOROOT
	if goroot == "" {
		return nil
	}
	overlay := map[string][]byte{}
	for pkg, files := range stdlibNoAsmOverlays {
		dir := filepath.Join(goroot, "src", filepath.FromSlash(pkg))
		for file, replacement := range files {
			path := filepath.Join(dir, file)
			if _, err := os.Stat(path); err != nil {
				continue
			}
			contents := []byte("package " + filepath.Base(pkg) + "\n")
			if replacement != "" {
				source, err := os.ReadFile(filepath.Join(dir, replacement))
				if err != nil {
					continue
				}
				contents = goBuildConstraintLine.ReplaceAll(source, nil)
			}
			overlay[path] = contents
		}
	}
	for pkg, files := range stdlibOverlayTransforms {
		dir := filepath.Join(goroot, "src", filepath.FromSlash(pkg))
		for file, transform := range files {
			path := filepath.Join(dir, file)
			source, err := os.ReadFile(path)
			if err != nil {
				continue
			}
			overlay[path] = transform(source)
		}
	}
	return overlay
}
