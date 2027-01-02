package main

import (
	"os/exec"
	"strings"
	"testing"
)

func TestPlainDurationFlag(t *testing.T) {
	goBin, rustBin := bothPrograms(t, "flags", "delay")
	for _, value := range []string{"-1s", "+1s", ".5s", "1.00000000000000000001s"} {
		cmd := exec.Command(rustBin, "-delay", value)
		var stderr strings.Builder
		cmd.Stderr = &stderr
		if stdout, exit, err := ran(cmd); err != nil || exit != 2 || stdout != "" || stderr.Len() == 0 {
			t.Fatalf("unsupported %q: %v exit %d output %q diagnostic %q", value, err, exit, stdout, stderr.String())
		}
	}
	for _, tc := range []struct {
		args string
		exit int
	}{
		{"", 0}, {"-delay 100ms", 0}, {"-delay=1.5s", 0}, {"--delay 2m30s", 0},
		{"--delay=1h0.5m3s", 0}, {"-delay 0", 0}, {"-delay=1.001s", 0},
		{"-delay=1us2µs3μs4ns", 0}, {"-delay 2h -delay=0.5ns", 0},
		{"-delay=9223372036854775807ns", 0}, {"-delay=9223372036854775808ns", 2},
		{"-- -wrong", 0}, {"- -wrong", 0}, {"file -delay 1s", 0},
		{"-h", 0}, {"--help", 0}, {"--help=value", 0},
		{"-wrong", 2}, {"---delay=1s", 2}, {"-delay", 2}, {"-delay=", 2},
		{"-delay=1", 2}, {"-delay=1.2.3s", 2}, {"-delay=.s", 2}, {"-delay=1s-1s", 2},
		{"-delay=1d", 2}, {"-delay=1e3s", 2}, {"-delay=9223372036854775807ns1ns", 2},
		{"-delay=-9223372036854775809ns", 2}, {"-delay=99999999999999999999999h", 2},
	} {
		var want string
		for _, bin := range []string{goBin, rustBin} {
			cmd := exec.Command(bin, strings.Fields(tc.args)...)
			cmd.Args[0] = "frames"
			var stderr strings.Builder
			cmd.Stderr = &stderr
			stdout, exit, err := ran(cmd)
			if err != nil || exit != tc.exit {
				t.Fatalf("%s %s: %v, exit %d, stderr %q", bin, tc.args, err, exit, stderr.String())
			}
			if tc.exit != 0 || strings.HasPrefix(tc.args, "-h") || strings.HasPrefix(tc.args, "--help") {
				const usage = "Usage of frames:\n  -delay duration\n    \tpause between frames (default 250ms)\n"
				message, ok := strings.CutSuffix(stderr.String(), usage)
				if stdout != "" || !ok || (tc.exit != 0) != (strings.TrimSpace(message) != "") {
					t.Fatalf("%s %s: output %q, diagnostic %q", bin, tc.args, stdout, stderr.String())
				}
			} else if stderr.Len() != 0 || stdout == "" {
				t.Fatalf("%s %s: output %q, diagnostic %q", bin, tc.args, stdout, stderr.String())
			}
			if bin == goBin {
				want = stdout
			} else if stdout != want {
				t.Fatalf("%s: Go %q, Rust %q", tc.args, want, stdout)
			}
		}
	}
}
