package main

import (
	"strings"
	"testing"
)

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
