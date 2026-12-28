package main

import (
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

const runtimeNotices = "../../rt/third-party-notices.txt"

func TestAnOutputCarriesTheRuntimesNotices(t *testing.T) {
	out := filepath.Join(t.TempDir(), "out")
	module := writeModule(t, map[string]string{
		"go.mod":  "module example.com/app\n\ngo 1.27\n",
		"main.go": "package main\n\nfunc main() { println(1) }\n",
	})
	if _, err := printedBy(t, func() error { return runWhole(module, out, t.TempDir(), oneOfEach[:1], false, true) }); err != nil {
		t.Fatal(err)
	}
	want, err := os.ReadFile(runtimeNotices)
	if err != nil {
		t.Fatal(err)
	}
	if readTree(t, out)["vendor/go/gort/third-party-notices.txt"] != string(want) {
		t.Error("vendor/go/gort does not carry the runtime's third-party notices")
	}
}

func TestNoticesNameFilesThatExist(t *testing.T) {
	named := regexp.MustCompile(`(?m)^    (\S+/\S+)$`)
	for _, notices := range []string{runtimeNotices, "../../tests/third-party-notices.txt"} {
		text, err := os.ReadFile(notices)
		if err != nil {
			t.Fatal(err)
		}
		if !strings.Contains(string(text), string(goLicense)) {
			t.Errorf("%s does not carry Go's license", notices)
		}
		files := named.FindAllStringSubmatch(string(text), -1)
		if len(files) == 0 {
			t.Errorf("%s names no file", notices)
		}
		for _, file := range files {
			if info, err := os.Stat(filepath.Join(filepath.Dir(notices), filepath.FromSlash(file[1]))); err != nil || info.IsDir() {
				t.Errorf("%s names %s, which is not a file there", notices, file[1])
			}
		}
	}
}
