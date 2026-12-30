package plain

import (
	"runtime"
	"strconv"
	"syscall"
	"testing"
)

func TestSystemErrors(t *testing.T) {
	for _, target := range []struct {
		system  string
		armOnly int
	}{{"linux", 133}, {"darwin", 106}} {
		for _, arch := range []string{"amd64", "arm64"} {
			messages, err := errorMessages(target.system, arch)
			if err != nil {
				t.Fatal(err)
			}
			if messages[2] != "no such file or directory" || messages[21] != "is a directory" || (len(messages) > target.armOnly) != (arch == "arm64") {
				t.Fatalf("%s/%s: %d messages", target.system, arch, len(messages))
			}
			if runtime.GOOS == target.system && runtime.GOARCH == arch {
				for i, text := range messages {
					if text == "" {
						text = "errno " + strconv.Itoa(i)
					}
					if syscall.Errno(i).Error() != text {
						t.Fatalf("errno %d: %q", i, text)
					}
				}
			}
		}
	}
}
