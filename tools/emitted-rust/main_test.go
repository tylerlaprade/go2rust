package main

import (
	"os"
	"path/filepath"
	"strings"
	"testing"
)

func TestBuildHonorsTheGeneratedCargoConfig(t *testing.T) {
	dir := t.TempDir()
	for name, contents := range map[string]string{
		"Cargo.toml":          "[package]\nname = \"configured\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
		".cargo/config.toml":  "[build]\nrustflags = [\"--cfg=from_project\"]\n",
		"src/main.rs":         `fn main() { print!("{}", cfg!(from_project)); }`,
		"expected_output.txt": "true",
	} {
		path := filepath.Join(dir, name)
		if err := os.MkdirAll(filepath.Dir(path), 0o755); err != nil {
			t.Fatal(err)
		}
		if err := os.WriteFile(path, []byte(contents), 0o644); err != nil {
			t.Fatal(err)
		}
	}
	p := program{name: "configured", source: dir, out: dir}
	if err := p.run(t.TempDir(), 1); err != nil {
		t.Fatal(err)
	}
}

func TestLimits(t *testing.T) {
	for _, test := range []struct {
		name, rust string
		goLines    int
		want       string
	}{
		{"plain", "fn f() {}\n", 1, ""},
		{"unsafe", "fn f() { unsafe { g() } }\n", 1, "unsafe code"},
		{"unsafe in a comment", "// unsafe\nfn f() {}\n", 1, ""},
		{"cfg", "#[cfg(target_os = \"linux\")]\nfn f() {}\n", 1, "only for some systems"},
		{"long", strings.Repeat("f();\n", 90), 10, "over the limit"},
	} {
		problems := strings.Join(overLimits(map[string]string{"a.rs": test.rust}, test.goLines), "\n")
		if (test.want == "") != (problems == "") || !strings.Contains(problems, test.want) {
			t.Errorf("%s: got %q, want %q", test.name, problems, test.want)
		}
	}
}

func TestRustThatRustfmtCannotReadFails(t *testing.T) {
	if err := readableByRustfmt("pub fn f() {}\n"); err != nil {
		t.Error(err)
	}
	if readableByRustfmt("go_struct!(A { n });\n    value f() -> isize = \"f() int\";\n") == nil {
		t.Error("Rust that rustfmt cannot read passed")
	}
}

func TestSupportCodeFollowsTheProgram(t *testing.T) {
	const (
		program = "pub struct A {\n    pub n: isize,\n}\n\nimpl<\n    K: GoValue,\n> A<K> {\n    pub fn for_each() {}\n}\npub fn main_go() {}\n"
		methods = "pub trait AMethods<K: GoValue> {\n    fn f(self);\n}\nimpl<K: GoValue> AMethods<K> for Ptr<A<K>> {\n}\n"
		support = "go_struct!(A { n });\nimpl<\n    K: GoValue,\n> GoType for A<K> {\n}\nfn __A_ptr_f() {}\n"
	)
	if problems := programAfterSupport(methods + program + support); problems != nil {
		t.Errorf("support after the program: got %q", problems)
	}
	if problems := programAfterSupport(support + program); len(problems) != 3 {
		t.Errorf("support before the program: got %q, want a problem for each of its 3 items", problems)
	}
	for _, item := range []string{"go_struct!(A { n });\n", "impl GoType for A {}\n", "impl GoType for Ptr<A> {}\n", "fn __A_ptr_f() {}\n"} {
		if programAfterSupport(item+"pub fn main_go() {}\n") == nil {
			t.Errorf("%q passed before the program", item)
		}
	}
}

func TestCommentsAreNotLinesOfGo(t *testing.T) {
	const program = "// Package main\npackage main\n\n/*\nf does\nnothing.\n*/\nfunc f() { // yet\n\t_ = `a\nb`\n} /* the\nend */\n"
	if got := goCodeLines([]byte(program)); got != 5 {
		t.Errorf("got %d lines of Go, want 5", got)
	}
}

func TestCompareSeesEveryFile(t *testing.T) {
	saved := map[string]string{"same.rs": "a", "changed.rs": "a\nb", "gone.rs": "a"}
	emitted := map[string]string{"same.rs": "a", "changed.rs": "a\nc", "new.rs": "a"}
	problems := compare(saved, emitted)
	if len(problems) != 3 {
		t.Fatalf("got %q", problems)
	}
	for i, name := range []string{"changed.rs", "gone.rs", "new.rs"} {
		if !strings.Contains(problems[i], "rust/"+name) {
			t.Errorf("problem %d is %q, want one about %s", i, problems[i], name)
		}
	}
}

func TestPackageTablesStayOutOfProgramFiles(t *testing.T) {
	const table = "go_metadata! { A }\n"
	for _, source := range []string{table, "pub fn main_go() {}\n" + table} {
		if len(programAfterSupport(source)) != 1 {
			t.Errorf("accepted a package table in %q", source)
		}
	}
	if problems := programAfterSupport("fn f() {\n    " + table + "}\n"); problems != nil {
		t.Errorf("local type table: %q", problems)
	}
}
