package main

import (
	"os"
	"strings"
	"testing"
)

func TestOnlyTheRuntimesReleaseIsAccepted(t *testing.T) {
	for version, ok := range map[string]bool{
		goRelease:          true,
		goRelease + ".13":  true,
		goRelease + "0.1":  false,
		"go1.23.4":         false,
		"go1.27.5":         false,
		"devel go1.28-abc": false,
	} {
		err := matchRelease(version)
		if (err == nil) != ok {
			t.Errorf("%s: %v", version, err)
		}
		if err != nil && !strings.Contains(err.Error(), "needs "+goRelease) {
			t.Errorf("%s: the message does not name the release needed: %v", version, err)
		}
	}
}

func TestGoModNamesTheRuntimesRelease(t *testing.T) {
	b, err := os.ReadFile("../../go.mod")
	if err != nil {
		t.Fatal(err)
	}
	for _, line := range strings.Split(string(b), "\n") {
		if version, ok := strings.CutPrefix(line, "go "); ok {
			if err := matchRelease("go" + version); err != nil {
				t.Error(err)
			}
			return
		}
	}
	t.Fatal("go.mod has no go line")
}
