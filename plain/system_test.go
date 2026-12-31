package plain

import (
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"syscall"
	"testing"
)

func runRust(t *testing.T, source string) string {
	t.Helper()
	dir := t.TempDir()
	file, binary := filepath.Join(dir, "main.rs"), filepath.Join(dir, "main.exe")
	if err := os.WriteFile(file, []byte(source), 0600); err != nil {
		t.Fatal(err)
	}
	if out, err := exec.Command("rustc", "--edition=2024", "-Dwarnings", "-o", binary, file).CombinedOutput(); err != nil {
		t.Fatalf("%v\n%s", err, out)
	}
	cmd := exec.Command(binary)
	cmd.Dir = dir
	out, err := cmd.CombinedOutput()
	if err != nil {
		t.Fatalf("%v\n%s", err, out)
	}
	return string(out)
}

func TestSystemErrorsReadAsInGo(t *testing.T) {
	const last = 140
	got := strings.Split(runRust(t, fmt.Sprintf(`%s
fn main() {
    for code in 1..=%d {
        print!("{}\0", message(&std::io::Error::from_raw_os_error(code)));
    }
}
`, errorMessage, last)), "\x00")
	named := 0
	for code := 1; code <= last; code++ {
		want := syscall.Errno(code).Error()
		if strings.HasPrefix(want, "errno ") || strings.HasPrefix(want, "winapi error ") {
			continue
		}
		named++
		if got[code-1] != want {
			t.Errorf("error %d reads %q, in Go %q", code, got[code-1], want)
		}
	}
	if named < 100 {
		t.Errorf("only %d errors have a text", named)
	}
}
