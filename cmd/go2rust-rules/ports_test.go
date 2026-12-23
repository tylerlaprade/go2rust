package main

import (
	"encoding/json"
	"flag"
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"slices"
	"strings"
	"testing"
)

var updatePorts = flag.Bool("update-ports", false, "write the supported targets to the README")

var portGaps = map[string]int{
	"linux/386":     1030,
	"linux/arm":     1030,
	"windows/386":   1030,
	"windows/amd64": 1028,
}

func TestFirstClassPorts(t *testing.T) {
	cmd := exec.Command("go", "tool", "dist", "list", "-json")
	out, err := cmd.Output()
	if err != nil {
		t.Fatalf("%s: %v", cmd, err)
	}
	var ports []struct {
		GOOS, GOARCH string
		FirstClass   bool
	}
	if err := json.Unmarshal(out, &ports); err != nil {
		t.Fatal(err)
	}
	first := make(map[string]bool)
	for _, port := range ports {
		if port.FirstClass {
			first[port.GOOS+"/"+port.GOARCH] = true
		}
	}
	if len(first) == 0 {
		t.Fatal("go tool dist reported no first-class ports")
	}
	for target := range first {
		if !slices.Contains(everyTarget, target) && portGaps[target] <= 0 {
			t.Errorf("%s is a first-class Go port. Support it or record the gap with its ledger item", target)
		}
	}
	for target, item := range portGaps {
		if !first[target] || slices.Contains(everyTarget, target) {
			t.Errorf("%s no longer belongs in the gaps for first-class ports (ledger #%d)", target, item)
		}
	}
}

func TestReadmeTargets(t *testing.T) {
	file := filepath.Join("..", "..", "README.md")
	data, err := os.ReadFile(file)
	if err != nil {
		t.Fatal(err)
	}
	const heading = "### Supported targets\n\n"
	before, section, ok := strings.Cut(string(data), heading)
	if !ok {
		t.Fatal("missing README section for supported targets")
	}
	_, after, ok := strings.Cut(section, "\n\n")
	if !ok {
		t.Fatal("missing end of supported targets")
	}
	var list strings.Builder
	for _, target := range everyTarget {
		fmt.Fprintf(&list, "- `%s`\n", target)
	}
	want := before + heading + list.String() + "\n" + after
	if string(data) == want {
		return
	}
	if !*updatePorts {
		t.Fatal("refresh the README with go test ./cmd/go2rust-rules -run TestReadmeTargets -update-ports")
	}
	if err := os.WriteFile(file, []byte(want), 0o644); err != nil {
		t.Fatal(err)
	}
}
