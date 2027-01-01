package main

import (
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

var (
	hidesAWarning = regexp.MustCompile(`(?m)#!?\[[^\]]*\b(?:allow|expect)\s*\(`)
	quietFlag     = regexp.MustCompile(`(?:-A|--allow|--cap-lints).*`)
	lintTable     = regexp.MustCompile(`(?m)^\s*\[(?:workspace\.)?lints\b.*\n(?:[^\[\n].*\n|\n)*|^\s*(?:workspace\.)?lints\b.*`)
	loweredLint   = regexp.MustCompile(`(?m)^(?:\[lints\.rust\]|(?:arithmetic_overflow|unconditional_panic) = "warn")?\n`)
)

func hiddenWarning(file, text string) string {
	if strings.HasSuffix(file, ".toml") {
		for _, table := range lintTable.FindAllString(text, -1) {
			if other := loweredLint.ReplaceAllString(table, ""); other != "" {
				return other
			}
		}
		return quietFlag.FindString(text)
	}
	return hidesAWarning.FindString(text)
}

func TestOnlyALoweredLintIsLetThrough(t *testing.T) {
	const lowered = "[package]\nname = \"p\"\n\n[lints.rust]\narithmetic_overflow = \"warn\"\nunconditional_panic = \"warn\"\n\n[profile.dev]\noverflow-checks = false\n"
	if found := hiddenWarning("Cargo.toml", lowered); found != "" {
		t.Errorf("a lowered lint is refused: %q", found)
	}
	for _, manifest := range []string{
		strings.Replace(lowered, `overflow = "warn"`, `overflow = "allow"`, 1),
		strings.Replace(lowered, `panic = "warn"`, `panic = { level = "allow", priority = 1 }`, 1),
		strings.Replace(lowered, "unconditional_panic", "dead_code", 1),
		strings.Replace(lowered, "[lints.rust]", "[lints.clippy]", 1),
		strings.Replace(lowered, "[lints.rust]", "[workspace.lints.rust]", 1),
		lowered + "\n[lints.clippy]\nall = \"allow\"\n",
		"[lints]\nworkspace = true\n",
		"lints.rust.dead_code = \"allow\"\n",
	} {
		if hiddenWarning("Cargo.toml", manifest) == "" {
			t.Errorf("nothing is found in\n%s", manifest)
		}
	}
	for _, flags := range []string{`rustflags = ["-Awarnings"]`, `rustflags = ["-A", "dead_code"]`, `rustflags = "--cap-lints allow"`} {
		if hiddenWarning(".cargo/config.toml", flags+"\n") == "" {
			t.Errorf("nothing is found in %s", flags)
		}
	}
	for _, rust := range []string{"#![allow(dead_code)]", "#[expect(unused)]", "#[cfg_attr(all(), allow(dead_code))]"} {
		if hiddenWarning("src/main.rs", rust+"\n") == "" {
			t.Errorf("nothing is found in %s", rust)
		}
	}
}

func TestAUsersPackageInTheCacheHidesNoWarning(t *testing.T) {
	src := writeModule(t, map[string]string{
		"go.mod":     "module example\n\ngo 1.27\n",
		"main.go":    "package main\n\nimport (\n\t\"example/top\"\n\t\"unicode/utf8\"\n)\n\nfunc main() { println(top.Next(), utf8.RuneLen('a')) }\n",
		"top/top.go": "package top\n\nfunc Next() int8 {\n\ttop := int8(127)\n\treturn top + 1\n}\n",
	})
	cache := t.TempDir()
	if err := run(src, t.TempDir(), "", cache, everyTarget); err != nil {
		t.Fatal(err)
	}
	library := filepath.Join(cache, goVersion())
	own := readTree(t, filepath.Join(library, "go_example_top"))
	if len(own) == 0 || !strings.Contains(own["Cargo.toml"], "arithmetic_overflow = \"warn\"") {
		t.Errorf("the package's Cargo.toml doesn't lower the lint that its sum sets off:\n%s", own["Cargo.toml"])
	}
	for name, text := range own {
		if found := hiddenWarning(name, text); found != "" {
			t.Errorf("%s hides a warning with %s", name, found)
		}
	}
	hidden := false
	for name, text := range readTree(t, filepath.Join(library, "go_unicode_utf8")) {
		hidden = hidden || hiddenWarning(name, text) != ""
	}
	if !hidden {
		t.Error("nothing is found in Go's own library, which keeps its header, so this shows nothing")
	}
}
