package main

import (
	"os"
	"path/filepath"
	"slices"
	"strings"
	"testing"
	"time"
)

func TestCannotReportRatiosWithoutRunning(t *testing.T) {
	if _, err := check(0, "", "", ""); err == nil || !strings.Contains(err.Error(), "at least one round") {
		t.Fatalf("zero rounds: %v", err)
	}
}

func TestOverLimits(t *testing.T) {
	measurements := []measurement{
		{"slower", 100, 131},
		{"within", 100, 130},
		{"unlimited", 100, 10},
	}
	got := overLimits(measurements, map[string]float64{"slower": 1.3, "within": 1.3, "gone": 1})
	want := []string{
		"slower: takes 1.31 times as long as the Go, over the limit of 1.30",
		"unlimited: has no limit",
		"gone: has a limit, and the program doesn't run it",
	}
	if !slices.Equal(got, want) {
		t.Errorf("got %q, want %q", got, want)
	}
}

func TestReportShowsEarlierRunsNewestFirst(t *testing.T) {
	dir := t.TempDir()
	for name, text := range map[string]string{
		"1": `{"Commit": "aaaaaaaaaa", "When": "2026-01-02T00:00:00Z", "Size": {"Go": 1000000, "Rust": 5000000}, "Measurements": [{"Case": "old", "Go": 100, "Rust": 150}]}`,
		"2": `{"Commit": "bbbbbbbbbb", "When": "2026-01-03T00:00:00Z", "Size": {"Go": 1000000, "Rust": 4000000}, "Measurements": [{"Case": "old", "Go": 100, "Rust": 175}]}`,
	} {
		if err := os.Mkdir(filepath.Join(dir, name), 0o755); err != nil {
			t.Fatal(err)
		}
		if err := os.WriteFile(filepath.Join(dir, name, "speed.json"), []byte(text), 0o644); err != nil {
			t.Fatal(err)
		}
	}
	before, err := readRecords(dir)
	if err != nil {
		t.Fatal(err)
	}
	second := time.Second
	got := report(record{Size: size{2_000_000, 6_000_000}, Measurements: []measurement{{"old", second, 2 * second}, {"new", second, second}}}, before)
	for _, want := range []string{
		"| | Go | Rust | Limit | Now | Jan 3 bbbbbbb | Jan 2 aaaaaaa |\n|---|---:|---:|---:|---:|---:|---:|\n",
		"| old | 1000 ms | 2000 ms | 0.00 | 2.00 | 1.75 | 1.50 |\n",
		"| 3.00 | 4.00 | 5.00 |\n",
		"| size of the program | 2.0 MB | 6.0 MB |",
		"| new | 1000 ms | 1000 ms | 0.00 | 1.00 | | |\n",
	} {
		if !strings.Contains(got, want) {
			t.Errorf("missing %q in:\n%s", want, got)
		}
	}
}

func TestSizeLimitRejectsLostSavings(t *testing.T) {
	for lost, times := range map[string]int64{
		"building descriptors in one crate": 8755,
		"leaving out symbols":               6944,
	} {
		if overSize(size{100, times}, stopgapTimesTheSizeOfGo) == nil {
			t.Errorf("the size without the savings from %s passed", lost)
		}
	}
}

func TestOverSize(t *testing.T) {
	if got := overSize(size{100, 300}, 3); got != nil {
		t.Errorf("at the limit: got %q", got)
	}
	want := []string{"the program is 3.01 times the size of the Go, over the limit of 3.00"}
	if got := overSize(size{100, 301}, 3); !slices.Equal(got, want) {
		t.Errorf("over the limit: got %q, want %q", got, want)
	}
}
