package main

import (
	"bytes"
	"embed"
	"fmt"
	"go/ast"
	"go/token"
	"maps"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"slices"
	"strconv"
	"strings"

	"golang.org/x/tools/go/packages"

	"go2rust/order"
)

//go:embed fused_sums
var knownFusedSums embed.FS

type fusedSums struct {
	root   string
	places map[string]map[order.Place]order.Merged
	text   string
}

func fusedSumsFor(srcDir, cacheDir, release string) *fusedSums {
	name := release + ".txt"
	text, err := knownFusedSums.ReadFile("fused_sums/" + name)
	if err != nil {
		text, err = keptFusedSums(filepath.Join(cacheDir, "fused_sums", name))
	}
	var root string
	if err == nil {
		root, err = goRoot(srcDir)
	}
	if err != nil {
		fmt.Fprintf(os.Stderr, "go2rust-rules: on ARM, the standard library's floating-point sums can differ from %s's in the last digit, because listing the ones it rounds once failed: %v\n", release, err)
		return &fusedSums{}
	}
	return &fusedSums{root: root, places: parseFusedSums(string(text)), text: string(text)}
}

func goRoot(srcDir string) (string, error) {
	cmd := exec.Command("go", "env", "GOROOT")
	cmd.Dir = srcDir
	out, err := cmd.Output()
	return strings.TrimSpace(string(out)), err
}

func keptFusedSums(file string) ([]byte, error) {
	if text, err := os.ReadFile(file); err == nil {
		return text, nil
	}
	text, err := listFusedSums()
	if err != nil {
		return nil, err
	}
	if err := os.MkdirAll(filepath.Dir(file), 0o755); err != nil {
		return nil, err
	}
	made, err := os.CreateTemp(filepath.Dir(file), "making")
	if err != nil {
		return nil, err
	}
	defer os.Remove(made.Name())
	_, err = made.Write(text)
	if closed := made.Close(); err == nil {
		err = closed
	}
	if err != nil {
		return nil, err
	}
	return text, os.Rename(made.Name(), file)
}

func listFusedSums() ([]byte, error) {
	found := map[string]map[order.Place]order.Merged{}
	for _, target := range everyTarget {
		goos, goarch, _ := strings.Cut(target, "/")
		if goarch != "arm64" {
			continue
		}
		cmd := exec.Command("go", "build", "-gcflags=std=-d=fmahash=vy", "std")
		cmd.Env = append(os.Environ(), "CGO_ENABLED=0", "GOFLAGS=", "GOOS="+goos, "GOARCH="+goarch)
		out, err := cmd.CombinedOutput()
		if err != nil {
			last := bytes.TrimSpace(out)
			return nil, fmt.Errorf("%s: %w: %s", strings.Join(cmd.Args, " "), err, last[bytes.LastIndexByte(last, '\n')+1:])
		}
		addFusedSums(found, string(out))
	}
	if len(found) == 0 {
		return nil, fmt.Errorf("the compiler named none")
	}
	return formatFusedSums(found), nil
}

var fusedSumAlone = regexp.MustCompile(`(?m)^fmahash triggered [^;\n]*[/\\]src[/\\]([^;\n]+?):(\d+):(\d+) [01]+$`)

func addFusedSums(found map[string]map[order.Place]order.Merged, output string) {
	for _, m := range fusedSumAlone.FindAllStringSubmatch(output, -1) {
		file := strings.ReplaceAll(m[1], `\`, "/")
		line, _ := strconv.Atoi(m[2])
		column, _ := strconv.Atoi(m[3])
		if found[file] == nil {
			found[file] = map[order.Place]order.Merged{}
		}
		found[file][order.Place{Line: line, Column: column}] = order.OnlyProduct
	}
}

func formatFusedSums(found map[string]map[order.Place]order.Merged) []byte {
	var b bytes.Buffer
	for _, file := range slices.Sorted(maps.Keys(found)) {
		b.WriteString(file)
		for _, at := range slices.SortedFunc(maps.Keys(found[file]), order.Place.Compare) {
			b.WriteString(" " + at.String() + string(found[file][at]))
		}
		b.WriteString("\n")
	}
	return b.Bytes()
}

func parseFusedSums(text string) map[string]map[order.Place]order.Merged {
	files := map[string]map[order.Place]order.Merged{}
	for line := range strings.Lines(text) {
		fields := strings.Fields(line)
		files[fields[0]] = map[order.Place]order.Merged{}
		for _, at := range fields[1:] {
			line, column, _ := strings.Cut(at, ":")
			column = strings.TrimRight(column, "<>")
			merged := order.Merged(strings.TrimLeft(at, "0123456789:"))
			l, _ := strconv.Atoi(line)
			c, _ := strconv.Atoi(column)
			files[fields[0]][order.Place{Line: l, Column: c}] = merged
		}
	}
	return files
}

func (s *fusedSums) roundOnce(p *packages.Package) []string {
	var left []string
	for _, file := range p.Syntax {
		for _, at := range order.RoundSumsOnce(p.Fset, p.TypesInfo, p.Types, file, s.in(p.Fset, file)) {
			left = append(left, p.Fset.Position(file.Package).Filename+":"+at.String())
		}
	}
	return left
}

func (s *fusedSums) in(fset *token.FileSet, file *ast.File) map[order.Place]order.Merged {
	if s.root == "" {
		return nil
	}
	rel, err := filepath.Rel(filepath.Join(s.root, "src"), fset.PositionFor(file.Package, false).Filename)
	if err != nil {
		return nil
	}
	return s.places[filepath.ToSlash(rel)]
}

func reportRoundedTwice(translators []*translator) {
	places := map[string]bool{}
	for _, t := range translators {
		for _, at := range t.roundedTwice {
			places[at] = true
		}
	}
	if len(places) > 0 {
		fmt.Fprintf(os.Stderr, "go2rust-rules: on ARM, %d of the standard library's floating-point sums can differ from Go's in the last digit, because this translator does not know which product each rounds with: %s\n", len(places), strings.Join(slices.Sorted(maps.Keys(places)), ", "))
	}
}
