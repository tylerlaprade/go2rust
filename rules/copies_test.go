package rules

import (
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"strconv"
	"strings"
	"testing"
)

const readsOfAPlace = `use gort::prelude::*;
use gort::Slice;

#[derive(Clone, Copy)]
pub struct Point {
    pub n: isize,
    pub a: [isize; 2],
    pub inner: [Inner; 2],
    pub next: Ptr<Point>,
}

#[derive(Clone, Copy)]
pub struct Inner {
    pub n: isize,
}

impl Zero for Point {
    fn zero() -> Self {
        Point { n: 0, a: [0; 2], inner: [Inner { n: 0 }; 2], next: Zero::zero() }
    }
}

impl Point {
    pub fn bump(&mut self) {
        self.n += 1;
    }
    pub fn size(&self) -> isize {
        self.n
    }
}

pub fn update(p: &mut Point) {
    p.n = 5;
}

pub mod shapes {
    use super::Point;
    use gort::prelude::*;

    pub static Center: Global<Point> = Global::new();
}

pub fn reads(p: Ptr<Point>, s: Slice<Point>) -> isize {
    let held = &get!(p);
    let mut own = get!(p);
    update(&mut own);
    let mut total = held.n + get!(p).size() + get!(p).n + get!(p).a[0] + get!(s[0isize].n);
    total += get!(shapes::Center).n + get!(shapes::Center.n) + get!(*p).n + get!(*get!(p.next)).n + get!(*own.next).n;
    for n in get!(p).a {
        total += n;
    }
    match get!(p.n) {
        0 => total,
        n => n + own.n,
    }
}
`

func TestAChangeToWhatGetReadDoesNotCompile(t *testing.T) {
	dir := t.TempDir()
	rt, err := filepath.Abs("../rt")
	if err != nil {
		t.Fatal(err)
	}
	manifest := `[package]
name = "place_check"
version = "0.1.0"
edition = "2021"
[lib]
path = "lib.rs"
[dependencies]
gort = { path = ` + strconv.Quote(filepath.ToSlash(rt)) + ` }
`
	if err := os.WriteFile(filepath.Join(dir, "Cargo.toml"), []byte(manifest), 0o644); err != nil {
		t.Fatal(err)
	}
	check := func(rust string) (string, error) {
		t.Helper()
		if err := os.WriteFile(filepath.Join(dir, "lib.rs"), []byte(rust), 0o644); err != nil {
			t.Fatal(err)
		}
		cmd := exec.Command("cargo", "check", "--manifest-path", filepath.Join(dir, "Cargo.toml"), "--jobs", "2", "--target-dir", filepath.Join(dir, "target"))
		cmd.Dir = rt
		out, err := cmd.CombinedOutput()
		return string(out), err
	}
	if out, err := check(readsOfAPlace); err != nil {
		t.Fatalf("reads failed: %v\n%s", err, out)
	}
	rust := readsOfAPlace
	first := strings.Count(rust, "\n") + 1
	changes := []struct{ change, diagnostic string }{
		{"update(&mut get!(p));", "E0596"},
		{"get!(p).bump();", "E0596"},
		{"get!(p).n = 5;", "E0594"},
		{"get!(p).n += 5;", "E0594"},
		{"get!(p).a[0] = 5;", "E0594"},
		{"get!(p.inner[1isize]).n = 5;", "E0594"},
		{"get!(s[1isize]).n = 5;", "E0594"},
		{"get!(shapes::Center).n = 5;", "E0594"},
		{"get!(*p).n = 5;", "E0594"},
		{"get!(*get!(p.next)).n = 5;", "E0594"},
		{"get!(*get!(p.next)).bump();", "E0596"},
		{"update(&mut get!(*get!(p.next)));", "E0596"},
	}
	for i, c := range changes {
		rust += fmt.Sprintf("pub fn change%d(p: Ptr<Point>, s: Slice<Point>) { %s }\n", i, c.change)
	}
	out, err := check(rust)
	if err == nil {
		t.Fatal("changes to copies compiled")
	}
	found := map[string]string{}
	for _, at := range regexp.MustCompile(`error\[(E[0-9]+)\].*\n +--> lib\.rs:([0-9]+):`).FindAllStringSubmatch(out, -1) {
		found[at[2]] = at[1]
	}
	for i, c := range changes {
		if got := found[strconv.Itoa(first+i)]; got != c.diagnostic {
			t.Errorf("%s gives %q, want %s", c.change, got, c.diagnostic)
		}
	}
	if t.Failed() {
		t.Log(out)
	}
}
