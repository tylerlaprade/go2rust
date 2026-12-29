package main

import (
	"os"
	"slices"
	"strings"
	"testing"
	"time"
)

func TestTable(t *testing.T) {
	r := row{name: "hello",
		rust:      sizes{48, 99, 240280, [6]int{334077, 334077, 334077, 334077, 542752, 542752}, [6]int{}, 9361753, 62, 5100000},
		before:    sizes{50, 99, 240280, [6]int{334077, 334077, 334077, 334077, 542752, 600000}, [6]int{}, 9361753, 62, 5200000},
		golang:    sizes{7, 3, 61234, [6]int{}, [6]int{}, 95, 50, 2400000},
		rustBuild: 90 * time.Second, goBuild: 5 * time.Second}
	want := "| hello | 48, was 50 (7) | 99 (3) | 240,280 (61,234) | 9,362 (0.1) | 62 (50) | 90.0 (5.0) | 5,100, was 5,200 (2,400) |\n"
	downloaded := "| hello | 334,077 (0) | 334,077 (0) | 334,077 (0) | 334,077 (0) | 542,752 (0) | 542,752, was 600,000 (0) |\n"
	if got := table([]row{r}, true); !strings.Contains(got, want) || !strings.HasSuffix(got, downloaded) {
		t.Errorf("got\n%s\nwant in it\n%s\nand at its end\n%s", got, want, downloaded)
	}
	if got := table([]row{r}, false); strings.Contains(got, "Build") {
		t.Errorf("a table without builds has their columns:\n%s", got)
	}
}

func TestLinkedTable(t *testing.T) {
	rows := []row{{name: "plain"}, {name: "uses it", links: []string{"gc"}, rust: sizes{CLines: [6]int{0, 0, 0, 0, 0, 5}}}}
	linked := map[string]linkedLibrary{"gc": {Name: "gc", Version: "8.2.12", Lines: [6]int{1000, 1000, 900, 900, 800, 800}}}
	got := linkedTable(rows, linked, []string{"brew install bdw-gc"})
	for _, want := range []string{"| plain |  | 0 | 0 | 0 | 0 | 0 | 0 |\n", "| uses it | gc 8.2.12 | 1,000 | 1,000 | 900 | 900 | 800 | 805 |\n", "- `brew install bdw-gc`\n"} {
		if !strings.Contains(got, want) {
			t.Errorf("got\n%s\nwithout\n%s", got, want)
		}
	}
	if got := linkedTable(rows[:1], nil, []string{"brew install bdw-gc"}); strings.Contains(got, "brew") {
		t.Errorf("a program that links nothing is told to install something:\n%s", got)
	}
}

func TestTheReadmeSaysWhatToInstall(t *testing.T) {
	readme, err := os.ReadFile("../../README.md")
	if err != nil {
		t.Fatal(err)
	}
	steps := installs(string(readme))
	for _, want := range []string{"brew install ", "sudo apt install ", "& "} {
		if !slices.ContainsFunc(steps, func(step string) bool { return strings.HasPrefix(step, want) }) {
			t.Errorf("the README has no step that starts with %q: %q", want, steps)
		}
	}
}

func TestLinkedIn(t *testing.T) {
	got, err := linkedIn([]byte(`{"reason":"compiler-artifact"}` + "\n" + `{"reason":"build-script-executed","linked_libs":["dylib=gc","static:-bundle=gc"]}` + "\n"))
	if err != nil || !slices.Equal(got, []string{"gc"}) {
		t.Errorf("got %q, %v", got, err)
	}
}
