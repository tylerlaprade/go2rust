package main

import (
	"os/exec"
	"path/filepath"
	"strings"
	"testing"
	"time"
)

func TestPlainLogClock(t *testing.T) {
	goBin, rustBin := bothPrograms(t, "clock", "timestamps")
	for _, test := range []struct {
		args   []string
		status int
		last   string
	}{
		{nil, 1, "missing"}, {[]string{"write"}, 0, "wrote note"},
	} {
		for _, binary := range []string{goBin, rustBin} {
			cmd := exec.Command(binary, test.args...)
			cmd.Dir = t.TempDir()
			cmd.Stdin = strings.NewReader("one\n\xff\r\n")
			var stderr strings.Builder
			cmd.Stderr = &stderr
			start := time.Now().Unix()
			stdout, exit, err := ran(cmd)
			end := time.Now().Unix()
			if err != nil || exit != test.status || len(stdout) != 0 {
				t.Fatalf("%s: %v, exit %d, output %q, log %q", binary, err, exit, stdout, stderr.String())
			}
			rest := stderr.String()
			for _, want := range []string{"start", "one", "\xff", test.last} {
				line, next, ok := strings.Cut(rest, "\n")
				if !ok || !logAt(line, want, start, end) {
					t.Fatalf("%s: %q outside %d..%d or missing %q", binary, line, start, end, want)
				}
				rest = next
			}
			if rest != "" {
				t.Fatalf("%s: extra output %q", binary, rest)
			}
			files := readTree(t, cmd.Dir)
			if test.status == 0 && (len(files) != 1 || files["output/note"] != "test") || test.status != 0 && len(files) != 0 {
				t.Fatalf("%s: files %v", binary, files)
			}
		}
	}
}

func logAt(line, text string, start, end int64) bool {
	for second := start; second <= end; second++ {
		if line == "{app} "+time.Unix(second, 0).Format("2006/01/02 15:04:05")+" "+text {
			return true
		}
	}
	return false
}

func TestPlainLogDependency(t *testing.T) {
	for _, tc := range []struct {
		settings string
		timed    bool
	}{{"", true}, {"log.SetFlags(0);", false}} {
		dir := writeModule(t, map[string]string{"go.mod": "module example.org/when\n\ngo 1.27\n", "main.go": `package main;import "log";func main(){` + tc.settings + `log.Print("line")}`})
		out := filepath.Join(t.TempDir(), "out")
		printed, err := printedBy(t, func() error { return writeProgram(dir, out, nil, nil, false) })
		if err != nil {
			t.Fatal(err)
		}
		manifest := readTree(t, out)["Cargo.toml"]
		if strings.Contains(manifest, `chrono = { version = "`) != tc.timed || strings.Contains(printed, "chrono") != tc.timed {
			t.Errorf("%s: %s", printed, manifest)
		}
	}
}
