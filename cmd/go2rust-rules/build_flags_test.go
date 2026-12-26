package main

import (
	"os"
	"path/filepath"
	"strings"
	"testing"
)

func TestTheUsersTagsJoinTheTranslators(t *testing.T) {
	for _, c := range []struct{ goflags, want string }{
		{"", "-tags=purego,math_big_pure_go"},
		{"-tags=special\n", "-tags=purego,math_big_pure_go,special"},
		{"--tags=b,a,b,purego -v", "-tags=purego,math_big_pure_go,a,b"},
		{`'-tags=b a' "-ldflags=-s -w"`, "-tags=purego,math_big_pure_go,a,b"},
		{"-tags=first -tags=last", "-tags=purego,math_big_pure_go,last"},
		{`-mod=mod "-modfile=other mod/go.mod" -race`, `-tags=purego,math_big_pure_go -mod=mod "-modfile=other mod/go.mod"`},
	} {
		if got := parseBuildFlags(c.goflags).String(); got != c.want {
			t.Errorf("GOFLAGS=%s loads with %s, want %s", c.goflags, got, c.want)
		}
	}
}

func TestEachSetOfTagsHasItsOwnCache(t *testing.T) {
	cache := func(goflags string) string { return cacheFor("cache", everyTarget, parseBuildFlags(goflags)) }
	if plain := filepath.Join("cache", goVersion()); cache("") != plain || cache("-mod=mod") != plain {
		t.Errorf("without tags the cache is %s, want %s", cache(""), plain)
	}
	if cache("-tags=a") == cache("") || cache("-tags=a") == cache("-tags=b") {
		t.Errorf("crates translated with different tags share %s", cache("-tags=a"))
	}
	if cache("-tags=a,b") != cache("-tags=b,a") {
		t.Error("the order of the tags changes the cache")
	}
}

func TestTagsFromGOFLAGSChooseTheFiles(t *testing.T) {
	src := t.TempDir()
	for name, text := range map[string]string{
		"go.mod":   "module example\n\ngo 1.27\n",
		"main.go":  "package main\n\nfunc main() { println(tagged()) }\n",
		"tag_a.go": "//go:build !special\n\npackage main\n\nfunc tagged() string { return \"without\" }\n",
		"tag_b.go": "//go:build special\n\npackage main\n\nfunc tagged() string { return \"with\" }\n",
	} {
		if err := os.WriteFile(filepath.Join(src, name), []byte(text), 0o644); err != nil {
			t.Fatal(err)
		}
	}
	for goflags, want := range map[string]string{"": "without", "-tags=special": "with"} {
		t.Setenv("GOFLAGS", goflags)
		out := filepath.Join(t.TempDir(), "out")
		if err := run(src, out, "", filepath.Join(t.TempDir(), "cache"), []string{"linux/amd64"}); err != nil {
			t.Fatal(err)
		}
		files, _ := filepath.Glob(filepath.Join(out, "tag_*.rs"))
		if len(files) != 1 {
			t.Fatalf("GOFLAGS=%s translates %v, want one of the two files", goflags, files)
		}
		text, err := os.ReadFile(files[0])
		if err != nil {
			t.Fatal(err)
		}
		if !strings.Contains(string(text), `"`+want+`"`) {
			t.Errorf("GOFLAGS=%s translates %s, want the file that returns %q", goflags, files[0], want)
		}
	}
}
