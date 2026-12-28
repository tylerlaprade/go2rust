package main

import (
	"bytes"
	"encoding/json"
	"fmt"
	"os"
	"path/filepath"
	"slices"
	"strings"
)

type linkedLibrary struct {
	Name, Version string
	Lines         [len(systems)]int
}

func linkedIn(messages []byte) ([]string, error) {
	var names []string
	for line := range bytes.Lines(messages) {
		var message struct {
			LinkedLibs []string `json:"linked_libs"`
		}
		if err := json.Unmarshal(line, &message); err != nil {
			return nil, err
		}
		for _, lib := range message.LinkedLibs {
			names = append(names, lib[strings.LastIndex(lib, "=")+1:])
		}
	}
	slices.Sort(names)
	return slices.Compact(names), nil
}

var releases = map[string]struct{ pkgConfig, archive, whole string }{
	"gc": {"bdw-gc", "https://github.com/bdwgc/bdwgc/releases/download/v%[1]s/gc-%[1]s.tar.gz", "gc-%s/extra/gc.c"},
}

func measureLinked(name, work string) (linkedLibrary, error) {
	l := linkedLibrary{Name: name}
	release, ok := releases[name]
	if !ok {
		return l, fmt.Errorf("a program links %s, and nothing here knows where its source is", name)
	}
	version, err := output("", nil, "pkg-config", "--modversion", release.pkgConfig)
	if err != nil {
		return l, err
	}
	l.Version = strings.TrimSpace(string(version))
	dir := filepath.Join(work, "linked", name)
	if err := os.MkdirAll(dir, 0o755); err != nil {
		return l, err
	}
	archive := filepath.Join(dir, "source.tar.gz")
	if _, err := output("", nil, "curl", "--fail", "--silent", "--show-error", "--location", "--retry", "3", "--output", archive, fmt.Sprintf(release.archive, l.Version)); err != nil {
		return l, err
	}
	if _, err := output("", nil, "tar", "-xzf", archive, "-C", dir); err != nil {
		return l, err
	}
	whole := filepath.Join(dir, filepath.FromSlash(fmt.Sprintf(release.whole, l.Version)))
	for i, system := range systems {
		if l.Lines[i], err = linesCompiled(whole, system.target); err != nil {
			return l, err
		}
	}
	return l, nil
}

func linesCompiled(whole, target string) (int, error) {
	top := filepath.Dir(filepath.Dir(whole))
	listed, err := output(top, nil, "clang", "-MM", "-MG", "--target="+target, "-DGC_THREADS", "-DGC_BUILTIN_ATOMIC", "-I", "include", whole)
	if err != nil {
		return 0, err
	}
	total := 0
	_, files, _ := strings.Cut(strings.ReplaceAll(string(listed), "\\\n", " "), ":")
	for _, file := range strings.Fields(files) {
		if !filepath.IsAbs(file) {
			file = filepath.Join(top, file)
		}
		text, err := os.ReadFile(file)
		if os.IsNotExist(err) {
			continue
		}
		if err != nil {
			return 0, err
		}
		total += lines(text)
	}
	if total == 0 {
		return 0, fmt.Errorf("%s compiles no lines for %s", whole, target)
	}
	return total, nil
}

func installs(readme string) []string {
	var steps []string
	for line := range strings.Lines(readme) {
		line = strings.TrimSpace(line)
		for _, installer := range []string{"brew install ", "sudo apt install ", `& "$env:VCPKG_ROOT\vcpkg.exe" install `} {
			if strings.HasPrefix(line, installer) {
				step, _, _ := strings.Cut(line, "#")
				steps = append(steps, strings.TrimSpace(step))
			}
		}
	}
	return steps
}

func linkedTable(rows []row, linked map[string]linkedLibrary, steps []string) string {
	var b strings.Builder
	b.WriteString("\nC code the program needs, in lines, for each system:\n\n| Program | Links |")
	for _, system := range systems {
		fmt.Fprintf(&b, " %s |", system.name)
	}
	b.WriteString("\n|---|---|" + strings.Repeat("---|", len(systems)) + "\n")
	needs := false
	for _, r := range rows {
		names, total := []string{}, r.rust.CLines
		for _, name := range r.links {
			l := linked[name]
			names = append(names, name+" "+l.Version)
			for i := range systems {
				total[i] += l.Lines[i]
			}
		}
		needs = needs || len(names) > 0
		fmt.Fprintf(&b, "| %s | %s |", r.name, strings.Join(names, ", "))
		for i := range systems {
			fmt.Fprintf(&b, " %s |", grouped(total[i]))
		}
		b.WriteString("\n")
	}
	b.WriteString("\nBefore `cargo build`, every program needs Rust and the linker it uses: Xcode's command line tools, GCC or Clang, or Microsoft's build tools.\n")
	if needs {
		b.WriteString("Programs that link a C library also need one of these:\n\n")
		for _, step := range steps {
			fmt.Fprintf(&b, "- `%s`\n", step)
		}
	}
	return b.String()
}
