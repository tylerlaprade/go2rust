package main

import (
	"fmt"
	"maps"
	"slices"
	"strconv"
	"strings"
	"time"
)

var systems = [...]struct{ name, target string }{
	{"Mac ARM", "aarch64-apple-darwin"},
	{"Mac Intel", "x86_64-apple-darwin"},
	{"Linux ARM", "aarch64-unknown-linux-gnu"},
	{"Linux Intel", "x86_64-unknown-linux-gnu"},
	{"Windows ARM", "aarch64-pc-windows-msvc"},
	{"Windows Intel", "x86_64-pc-windows-msvc"},
}

type sizes struct {
	OwnLines        int
	ManifestLines   int
	LibraryLines    int
	DownloadedLines [len(systems)]int
	FolderBytes     int
	Crates          int
	ProgramBytes    int
}

type measure struct {
	name string
	of   func(*sizes) *int
}

var measures = append(downloads(), []measure{
	{"lines of its own Rust", func(s *sizes) *int { return &s.OwnLines }},
	{"lines of Cargo.toml", func(s *sizes) *int { return &s.ManifestLines }},
	{"lines of Rust in vendor/", func(s *sizes) *int { return &s.LibraryLines }},
	{"bytes in the folder", func(s *sizes) *int { return &s.FolderBytes }},
	{"crates compiled", func(s *sizes) *int { return &s.Crates }},
	{"bytes in the release program", func(s *sizes) *int { return &s.ProgramBytes }},
}...)

func downloads() []measure {
	var each []measure
	for i, system := range systems {
		each = append(each, measure{"lines of Rust in the crates it downloads and builds for " + system.name, func(s *sizes) *int { return &s.DownloadedLines[i] }})
	}
	return each
}

type row struct {
	name                 string
	rust, before, golang sizes
	rustBuild, goBuild   time.Duration
	asTarget             string
}

func worse(before, now map[string]sizes) []string {
	var problems []string
	for _, name := range slices.Sorted(maps.Keys(now)) {
		had, ok := before[name]
		if !ok {
			continue
		}
		has := now[name]
		for _, m := range measures {
			if was, is := *m.of(&had), *m.of(&has); is > was {
				problems = append(problems, fmt.Sprintf("%s: %s %s, up from %s", name, grouped(is), m.name, grouped(was)))
			}
		}
	}
	return problems
}

func table(rows []row, built bool) string {
	var b strings.Builder
	b.WriteString("Each number is for the Rust, with what it was before if it changed, and Go's in parentheses.\n\n")
	b.WriteString("| Program | Own lines | Cargo.toml (go.mod) lines | Library lines | Folder, KB | Crates (packages) | As written by hand |")
	if built {
		b.WriteString(" Build, s | Program, KB |")
	}
	b.WriteString("\n|---|---|---|---|---|---|---|")
	if built {
		b.WriteString("---|---|")
	}
	b.WriteString("\n")
	beside := func(rust, before, golang int, shown func(int) string) {
		was := ""
		if before != rust && before != 0 {
			was = ", was " + shown(before)
		}
		fmt.Fprintf(&b, " %s%s (%s) |", shown(rust), was, shown(golang))
	}
	for _, r := range rows {
		fmt.Fprintf(&b, "| %s |", r.name)
		beside(r.rust.OwnLines, r.before.OwnLines, r.golang.OwnLines, grouped)
		beside(r.rust.ManifestLines, r.before.ManifestLines, r.golang.ManifestLines, grouped)
		beside(r.rust.LibraryLines, r.before.LibraryLines, r.golang.LibraryLines, grouped)
		beside(r.rust.FolderBytes, r.before.FolderBytes, r.golang.FolderBytes, kilobytes)
		beside(r.rust.Crates, r.before.Crates, r.golang.Crates, grouped)
		fmt.Fprintf(&b, " %s |", r.asTarget)
		if built {
			fmt.Fprintf(&b, " %.1f (%.1f) |", r.rustBuild.Seconds(), r.goBuild.Seconds())
			beside(r.rust.ProgramBytes, r.before.ProgramBytes, r.golang.ProgramBytes, kilobytes)
		}
		b.WriteString("\n")
	}
	b.WriteString("\nLines of Rust in the crates it downloads and builds, for each system:\n\n| Program |")
	for _, system := range systems {
		fmt.Fprintf(&b, " %s |", system.name)
	}
	b.WriteString("\n|---|" + strings.Repeat("---|", len(systems)) + "\n")
	for _, r := range rows {
		fmt.Fprintf(&b, "| %s |", r.name)
		for i := range systems {
			beside(r.rust.DownloadedLines[i], r.before.DownloadedLines[i], r.golang.DownloadedLines[i], grouped)
		}
		b.WriteString("\n")
	}
	return b.String()
}

func kilobytes(bytes int) string {
	if bytes < 10_000 {
		return fmt.Sprintf("%.1f", float64(bytes)/1000)
	}
	return grouped((bytes + 500) / 1000)
}

func grouped(n int) string {
	digits := strconv.Itoa(n)
	for at := len(digits) - 3; at > 0; at -= 3 {
		digits = digits[:at] + "," + digits[at:]
	}
	return digits
}
