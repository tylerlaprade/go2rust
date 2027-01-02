package main

import (
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"testing"
)

func TestPlainScannerInPackage(t *testing.T) {
	dir := writeModule(t, map[string]string{
		"go.mod": "module example.org/read\n\ngo 1.27\n",
		"main.go": `package main
import "example.org/read/input"
func main(){input.Read()}`,
		"input/input.go": `package input
import ("bufio"; "os"; "fmt")
func Read(){
    s:=bufio.NewScanner(os.Stdin)
    for s.Scan(){fmt.Println(s.Text())}
    if err:=s.Err();err!=nil{fmt.Fprintln(os.Stderr,err); os.Exit(1)}
}`,
	})
	comparePlain(t, map[string]string{"scan": dir}, []plainInput{{stdin: "a\r\n\xff\nb"}, {stdin: strings.Repeat("a", 65535) + "\n"}, {}}, "dev")
}

func TestPlainLongLines(t *testing.T) {
	inGo, inRust := bothPrograms(t, "input", "lines_until")
	for _, n := range []int{65535, 65536, 65537} {
		line := strings.Repeat("\xff", n)
		for _, program := range []string{inGo, inRust} {
			cmd := exec.Command(program)
			cmd.Stdin = strings.NewReader("a\r\n\n" + line + "\r\nb\r")
			var stderr strings.Builder
			cmd.Stderr = &stderr
			out, err := cmd.Output()
			want := "lines? got a\ngot \n"
			if program == inGo {
				if !strings.HasPrefix(stderr.String(), "failed to read: ") || strings.TrimSpace(strings.TrimPrefix(stderr.String(), "failed to read: ")) == "" {
					t.Errorf("Go scanner diagnostic %q", stderr.String())
				}
			} else {
				want += "got " + line + "\ngot b\nno error\n"
				if stderr.Len() != 0 {
					t.Errorf("Rust scanner diagnostic %q", stderr.String())
				}
			}
			if err != nil || string(out) != want {
				t.Errorf("%s with %d bytes: %v, %s", program, n, err, firstDifference(string(out), want))
			}
		}
	}
}

func TestPlainTrimmedFileBytes(t *testing.T) {
	inGo, inRust := bothPrograms(t, "files", "kept_lines")
	line := " \u2003\xff\u00a0\t"
	long := strings.Repeat("x", 65537) + "\x00\xe2\x82"
	for _, program := range []string{inGo, inRust} {
		cmd := exec.Command(program, "sample")
		cmd.Dir = t.TempDir()
		if err := os.WriteFile(filepath.Join(cmd.Dir, "sample"), []byte(line+"\n"+long), 0600); err != nil {
			t.Fatal(err)
		}
		row := func(text string) string {
			return fmt.Sprintf("<%s> %d\n%d\n", text, len(text)+2, len(text)-1)
		}
		want, file := line+"\n"+row(line), "\xff\n"
		if program == inRust {
			want, file = long+"\n"+row(line)+row(long), "\u2003\xff\u00a0\n"+long+"\n"
		}
		want += strings.ReplaceAll(file, "\n", ";") + "\n"
		out, err := cmd.CombinedOutput()
		if err != nil || string(out) != want {
			t.Errorf("%s: %v, %s", program, err, firstDifference(string(out), want))
		}
		got, err := os.ReadFile(filepath.Join(cmd.Dir, "trimmed"))
		if err != nil || string(got) != file {
			t.Errorf("%s trimmed: %v, %s", program, err, firstDifference(string(got), file))
		}
	}
}
