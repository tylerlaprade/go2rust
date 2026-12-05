package main

import (
	"path/filepath"
	"strings"
	"testing"
)

// Formatting time.Now() looks up the local zone: time calls syscall's
// Getenv, Open, Read, Seek and Close, which were stubs that panicked. They
// are native-tier Rust now.
func TestTimeLocalZoneUsesNativeSyscalls(t *testing.T) {
	dir := generateSourceIoProject(t, "example.com/syscall-native", `package main

import (
	"fmt"
	"time"
)

func main() {
	fmt.Println(len(time.Now().Format("2006")))
}
`)
	stubsRS := mustReadFile(t, filepath.Join(dir, "vendor", sharedStdlibStubCrateName, "lib.rs"))
	start := strings.Index(stubsRS, "pub mod syscall {")
	if start < 0 {
		t.Fatalf("expected a syscall module:\n%s", stubsRS)
	}
	syscall := stubsRS[start:]
	syscall = syscall[:strings.Index(syscall, "\n}\n")]
	for _, name := range []string{"getenv", "open", "read", "seek", "close"} {
		if strings.Contains(syscall, name+" bridge: generic stub function body has no implementation") {
			t.Errorf("syscall.%s should be native, not a stub:\n%s", name, syscall)
		}
	}
	for _, want := range []string{"std::env::var_os(", "std::fs::OpenOptions::new()", "syscall_Errno(__err.raw_os_error()"} {
		if !strings.Contains(syscall, want) {
			t.Errorf("missing %q:\n%s", want, syscall)
		}
	}
}
