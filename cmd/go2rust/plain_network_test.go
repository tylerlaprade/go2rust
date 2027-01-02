package main

import (
	"fmt"
	"os/exec"
	"strings"
	"testing"
)

func TestPlainNetworks(t *testing.T) {
	var lines strings.Builder
	for _, ip := range []string{"10.20.30.40", "255.255.255.255", "::", "::1", "::1.2.3.4", "::ffff:0:0", "::ffff:192.0.2.77", "::ffff:c000:200", "::ffff:0:192.0.2.1", "2001:db8:0:0:1:0:0:1", "FFFF:ffff:ffff:ffff:ffff:ffff:ffff:ffff"} {
		for bits := range 130 {
			fmt.Fprintf(&lines, "%s/%d\n", ip, bits)
		}
	}
	for _, address := range []string{"", "/", "/8", "10.1.2.3/", "010.1.2.3/12", "0.0.0.0/00000000", "10.0.0.1/0024", "::1/0128", "::1/+1", "::/-0", "::/ 0", "::/0 ", " ::/0", ":: /0", "::/0/0", "::1%en0/64", "::%/0", "[::]/0", "::00000/0", "::01.2.3.4/120", "::1/99999999999999999", "::1/１２", "\xff/1", "::/\xff", "::/00000000000000000000000001"} {
		fmt.Fprintln(&lines, address)
	}
	comparePlain(t, plainPrograms(t, "networks"), []plainInput{{stdin: lines.String()}, {stdin: "192.0.2.1/24\n::ffff:192.0.2.77/120\ninvalid\r\n::ffff:1.2.3.4/95"}, {stdin: strings.Repeat("a", 65535) + "\n::/0\n"}, {}}, "dev", "release")
}

func TestPlainNetworksAfterLongLine(t *testing.T) {
	for _, name := range []string{"one", "many"} {
		inGo, inRust := bothPrograms(t, "networks", name)
		for _, program := range []string{inGo, inRust} {
			cmd := exec.Command(program)
			cmd.Stdin = strings.NewReader(strings.Repeat("a", 65536) + "\n::/0\n")
			var stderr strings.Builder
			cmd.Stderr = &stderr
			out, err := cmd.Output()
			want, diagnostic := "", ""
			if program == inRust {
				if name == "one" {
					want = "invalid\n::/0 00000000000000000000000000000000\n"
				} else {
					want, diagnostic = "::/0 00000000000000000000000000000000 1\n", "bad 0\n"
				}
			} else if name == "many" {
				diagnostic = stderr.String()
				if strings.TrimSpace(diagnostic) == "" {
					t.Error("Go did not report the long line")
				}
			}
			if err != nil || string(out) != want || stderr.String() != diagnostic {
				t.Errorf("%s: %v, stdout %q, stderr %q", program, err, out, stderr.String())
			}
		}
	}
}
