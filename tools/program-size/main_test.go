package main

import (
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"
	"time"
)

func TestWorse(t *testing.T) {
	was := sizes{OwnLines: 48, ManifestLines: 99, LibraryLines: 1000, DownloadedLines: [6]int{300, 300, 300, 300, 500, 500}, FolderBytes: 5000, Crates: 62, ProgramBytes: 700}
	for _, test := range []struct {
		name string
		now  sizes
		want []string
	}{
		{"the same", was, nil},
		{"fewer of everything", sizes{47, 98, 999, [6]int{299, 299, 299, 299, 499, 499}, 4999, 61, 699}, nil},
		{"a line more", sizes{49, 99, 1000, [6]int{300, 300, 300, 300, 500, 500}, 5000, 62, 700}, []string{"hello: 49 lines of its own Rust, up from 48"}},
		{"a library moved into a crate it downloads", sizes{3, 7, 999, [6]int{300, 300, 300, 300, 500, 501}, 5000, 63, 701}, []string{
			"hello: 501 lines of Rust in the crates it downloads and builds for Windows Intel, up from 500",
			"hello: 63 crates compiled, up from 62",
			"hello: 701 bytes in the release program, up from 700",
		}},
	} {
		t.Run(test.name, func(t *testing.T) {
			if got := worse(map[string]sizes{"hello": was}, map[string]sizes{"hello": test.now}); !reflect.DeepEqual(got, test.want) {
				t.Errorf("got %q, want %q", got, test.want)
			}
		})
	}
}

func TestTable(t *testing.T) {
	r := row{name: "hello", asTarget: "not yet",
		rust:      sizes{48, 99, 240280, [6]int{334077, 334077, 334077, 334077, 542752, 542752}, 9361753, 62, 5100000},
		before:    sizes{50, 99, 240280, [6]int{334077, 334077, 334077, 334077, 542752, 600000}, 9361753, 62, 5200000},
		golang:    sizes{7, 3, 61234, [6]int{}, 95, 50, 2400000},
		rustBuild: 90 * time.Second, goBuild: 5 * time.Second}
	want := "| hello | 48, was 50 (7) | 99 (3) | 240,280 (61,234) | 9,362 (0.1) | 62 (50) | not yet | 90.0 (5.0) | 5,100, was 5,200 (2,400) |\n"
	downloaded := "| hello | 334,077 (0) | 334,077 (0) | 334,077 (0) | 334,077 (0) | 542,752 (0) | 542,752, was 600,000 (0) |\n"
	if got := table([]row{r}, true); !strings.Contains(got, want) || !strings.HasSuffix(got, downloaded) {
		t.Errorf("got\n%s\nwant in it\n%s\nand at its end\n%s", got, want, downloaded)
	}
	if got := table([]row{r}, false); strings.Contains(got, "Build") {
		t.Errorf("a table without builds has their columns:\n%s", got)
	}
}

func TestTheHandWrittenRust(t *testing.T) {
	write := func(dir string, files map[string]string) {
		for name, text := range files {
			path := filepath.Join(dir, filepath.FromSlash(name))
			if err := os.MkdirAll(filepath.Dir(path), 0o755); err != nil {
				t.Fatal(err)
			}
			if err := os.WriteFile(path, []byte(text), 0o644); err != nil {
				t.Fatal(err)
			}
		}
	}
	wanted := map[string]string{"Cargo.toml": "[package]\n", "src/main.rs": "fn main() {}\n"}
	for _, test := range []struct {
		name            string
		wanted, written map[string]string
		differs         string
	}{
		{"none", nil, wanted, noTarget},
		{"the same", wanted, map[string]string{"Cargo.toml": "[package]\n", "src/main.rs": "fn main() {}\n", "Cargo.lock": "a", ".cargo/config.toml": "b", ".gitignore": "c"}, ""},
		{"another line", wanted, map[string]string{"Cargo.toml": "[package]\n", "src/main.rs": "fn main() { }\n"}, "src/main.rs is not the hand-written one"},
		{"without a file", wanted, map[string]string{"Cargo.toml": "[package]\n"}, "it has no src/main.rs"},
		{"with a library", wanted, map[string]string{"Cargo.toml": "[package]\n", "src/main.rs": "fn main() {}\n", "vendor/go/gort/lib.rs": ""}, "it also has vendor/go/gort/lib.rs"},
	} {
		t.Run(test.name, func(t *testing.T) {
			p := program{source: t.TempDir(), out: t.TempDir()}
			write(filepath.Join(p.source, target), test.wanted)
			write(p.out, test.written)
			if got, err := p.differsFromTarget(); err != nil || got != test.differs {
				t.Errorf("got %q, %v, want %q", got, err, test.differs)
			}
		})
	}
}

func TestTheHandWrittenRustStaysMet(t *testing.T) {
	notYetMet["waiting"] = true
	defer delete(notYetMet, "waiting")
	for _, test := range []struct {
		program, differs string
		problems         int
		shown            string
	}{
		{"waiting", "it also has vendor", 0, "not yet"},
		{"waiting", "", 1, "yes"},
		{"met", "", 0, "yes"},
		{"met", "it also has vendor", 1, "no longer"},
		{"other", noTarget, 0, "none yet"},
	} {
		r := row{name: test.program}
		if got := r.judge(test.differs); len(got) != test.problems || r.asTarget != test.shown {
			t.Errorf("%s, %q: got %q and shows %q, want %d problems and %q", test.program, test.differs, got, r.asTarget, test.problems, test.shown)
		}
	}
}
