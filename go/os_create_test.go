package main

import (
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"runtime"
	"strings"
	"syscall"
	"testing"
)

// os.Create returns the os stub's File, which writes through to the file
// it opened, so the File's methods and fmt.Fprintf compile and write to
// disk. It returned a separate GoFile, and a method call on it was written
// for os_File (DEV-150).
func TestOsCreateReturnsWriteThroughOsFile(t *testing.T) {
	dir := generateSourceIoProject(t, "example.com/os-create", `package main

import (
	"fmt"
	"os"
)

func main() {
	f, err := os.Create("out.txt")
	if err != nil {
		return
	}
	fmt.Fprintf(f, "n=%d\n", 1)
	f.WriteString("x")
	f.Close()
	data, _ := os.ReadFile("out.txt")
	fmt.Println(string(data))
}
`)
	rust := mustReadFile(t, filepath.Join(dir, "main.rs"))
	if stubs, err := os.ReadFile(filepath.Join(dir, "vendor", sharedStdlibStubCrateName, "lib.rs")); err == nil {
		rust += string(stubs)
	}
	if strings.Contains(rust, "GoFile") {
		t.Errorf("os.Create should not use the GoFile helper:\n%s", rust)
	}
	for _, want := range []string{
		"os::create(",
		"pub fn create<T0: GoStringArg>(_arg0: T0)",
		"match std::fs::OpenOptions::new().read(true).write(true).create(true).truncate(true).open(&path) {",
		"os_File { __go_disk: std::sync::Arc::new(std::sync::Mutex::new(Some(disk))), __go_name: path.clone(), ..Default::default() }",
		"format!(\"{} {}: file already closed\", op, self.__go_name)",
		"if self.__go_handle_closed.swap(true, std::sync::atomic::Ordering::SeqCst) {",
		`path_error("open", path, err)`,
		// Read takes the disk lock before it checks the closed flag.
		"let mut __disk = self.__go_disk.lock().unwrap();\n            if self.__go_handle_closed.load(std::sync::atomic::Ordering::SeqCst) {",
		"} else if let Some(__disk) = __disk.as_mut() {",
		"if let Some(__file) = __disk.take() {",
	} {
		if !strings.Contains(rust, want) {
			t.Errorf("missing %q:\n%s", want, rust)
		}
	}
}

// The os.OpenFile stub decodes flags with the values of the platform the
// program is translated for, as go/types gives them, not with those of the
// platform the translator was built on. A program translated for Linux
// passes Linux's O_APPEND (1024); a stub decoding macOS's (8) misses it.
func TestOsOpenFileStubDecodesTheTranslatedPlatformsFlags(t *testing.T) {
	type openFlags struct{ append, create, excl, sync, trunc int }
	flagsByGOOS := map[string]openFlags{
		"linux":  {append: 1024, create: 64, excl: 128, sync: 1052672, trunc: 512},
		"darwin": {append: 8, create: 512, excl: 2048, sync: 128, trunc: 1024},
	}
	// go/build reads GOOS once, when the process starts, and the export-data
	// importer caches packages for the whole process, so the translation for
	// another platform runs in a fresh copy of this test binary.
	target := os.Getenv("GO2RUST_TEST_TRANSLATE_FOR")
	if target == "" {
		target = "linux"
		if runtime.GOOS == "linux" {
			target = "darwin"
		}
		cmd := exec.Command(os.Args[0], "-test.run=^TestOsOpenFileStubDecodesTheTranslatedPlatformsFlags$", "-test.count=1")
		cmd.Env = append(os.Environ(), "GOOS="+target, "GOARCH=amd64", "CGO_ENABLED=0", "GO2RUST_TEST_TRANSLATE_FOR="+target)
		if out, err := cmd.CombinedOutput(); err != nil {
			t.Fatalf("translating for %s failed: %v\n%s", target, err, out)
		}
		return
	}
	dir := generateSourceIoProject(t, "example.com/os-open-file-target", `package main

import "os"

func main() {
	f, err := os.OpenFile("log.txt", os.O_APPEND|os.O_CREATE|os.O_WRONLY, 0644)
	if err != nil {
		return
	}
	f.Close()
}
`)
	rust := mustReadFile(t, filepath.Join(dir, "main.rs"))
	if stubs, err := os.ReadFile(filepath.Join(dir, "vendor", sharedStdlibStubCrateName, "lib.rs")); err == nil {
		rust += string(stubs)
	}
	want := flagsByGOOS[target]
	for _, line := range []string{
		fmt.Sprintf("if flag & %d != 0 { options.append(true); }", want.append),
		fmt.Sprintf("if flag & %d != 0 { if flag & %d != 0 { options.create_new(true); } else { options.create(true); } }", want.create, want.excl),
		fmt.Sprintf("let mut native = flag & %d;", want.sync),
		fmt.Sprintf("if flag & %d != 0 { if flag & %d != 0 { native |= %d; } else { options.truncate(true); } }", want.trunc, want.append, want.trunc),
	} {
		if !strings.Contains(rust, line) {
			t.Errorf("translated for %s, the stub should decode %s's flags; missing %q:\n%s", target, target, line, rust)
		}
	}
}

// os.OpenFile opens the file with OpenOptions set from Go's flags, and
// os.IsNotExist looks at the I/O error's kind through an *fs.PathError.
// Both were generic stubs that panicked (DEV-150).
func TestOsOpenFileAndIsNotExistUseTheDiskFile(t *testing.T) {
	dir := generateSourceIoProject(t, "example.com/os-open-file", `package main

import (
	"fmt"
	"os"
)

func main() {
	f, err := os.OpenFile("log.txt", os.O_APPEND|os.O_CREATE|os.O_WRONLY, 0644)
	if err != nil {
		return
	}
	f.WriteString("line\n")
	f.Close()
	_, err = os.OpenFile("missing.txt", os.O_RDONLY|os.O_SYNC, 0)
	fmt.Println(os.IsNotExist(err))
}
`)
	rust := mustReadFile(t, filepath.Join(dir, "main.rs"))
	if stubs, err := os.ReadFile(filepath.Join(dir, "vendor", sharedStdlibStubCrateName, "lib.rs")); err == nil {
		rust += string(stubs)
	}
	for _, want := range []string{
		"pub fn open_file<T0: GoStringArg, T1: 'static, T2: 'static>(_arg0: T0, _arg1: T1, _arg2: T2)",
		"let mut options = std::fs::OpenOptions::new();",
		"options.append(true);",
		"pub fn is_not_exist<T0: 'static>(_arg0: T0) -> bool {",
		"return io.kind() == std::io::ErrorKind::NotFound;",
		// OpenFile's error is a *PathError; IsNotExist classifies its cause.
		"if let Some(path_error) = err.downcast_ref::<fs_PathError>() {",
		"return inner.downcast_ref::<std::io::Error>().map_or(false, |io| io.kind() == std::io::ErrorKind::NotFound);",
		// O_SYNC has no OpenOptions setter and goes in with custom_flags.
		fmt.Sprintf("let mut native = flag & %d;", syscall.O_SYNC),
		"std::os::unix::fs::OpenOptionsExt::custom_flags(&mut options, native as i32);",
		// Close reports a failed close(2) rather than dropping the File.
		"if unsafe { close(__fd) } != 0 {",
	} {
		if !strings.Contains(rust, want) {
			t.Errorf("missing %q:\n%s", want, rust)
		}
	}
	if strings.Contains(rust, "open_file bridge: generic stub") || strings.Contains(rust, "is_not_exist bridge: generic stub") {
		t.Errorf("os.OpenFile and os.IsNotExist should not be generic stubs:\n%s", rust)
	}
}
