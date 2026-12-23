package main

import (
	"encoding/json"
	"flag"
	"fmt"
	"go/version"
	"net/http"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"strings"
)

const releases = "https://go.dev/dl/?mode=json&include=all"

func main() {
	move := flag.String("move", "", "a Go release, such as go1.28rc1, to put in go.mod and in the release the translator accepts; without it, the newest release is printed when go.mod's is older")
	flag.Parse()
	if err := run(*move); err != nil {
		fmt.Fprintln(os.Stderr, "newest-go:", err)
		os.Exit(1)
	}
}

func run(move string) error {
	if move != "" {
		return moveTo(".", move)
	}
	current, err := goModRelease(".")
	if err != nil {
		return err
	}
	published, err := publishedReleases()
	if err != nil {
		return err
	}
	if newest := newerRelease(current, published); newest != "" {
		fmt.Println(newest)
	}
	return nil
}

func goModRelease(root string) (string, error) {
	cmd := exec.Command("go", "mod", "edit", "-json")
	cmd.Dir = root
	out, err := cmd.Output()
	if err != nil {
		return "", fmt.Errorf("go mod edit -json: %w", err)
	}
	var mod struct{ Go string }
	if err := json.Unmarshal(out, &mod); err != nil {
		return "", err
	}
	if !version.IsValid("go" + mod.Go) {
		return "", fmt.Errorf("go.mod's go line is %q", mod.Go)
	}
	return "go" + mod.Go, nil
}

func publishedReleases() ([]string, error) {
	resp, err := http.Get(releases)
	if err != nil {
		return nil, err
	}
	defer resp.Body.Close()
	if resp.StatusCode != http.StatusOK {
		return nil, fmt.Errorf("%s: %s", releases, resp.Status)
	}
	var list []struct{ Version string }
	if err := json.NewDecoder(resp.Body).Decode(&list); err != nil {
		return nil, fmt.Errorf("%s: %w", releases, err)
	}
	var published []string
	for _, r := range list {
		published = append(published, r.Version)
	}
	if len(published) == 0 {
		return nil, fmt.Errorf("%s lists no release", releases)
	}
	return published, nil
}

func newerRelease(current string, published []string) string {
	newest := current
	for _, v := range published {
		if version.Compare(v, newest) > 0 {
			newest = v
		}
	}
	if version.Compare(version.Lang(newest), version.Lang(current)) <= 0 {
		return ""
	}
	return newest
}

var goRelease = regexp.MustCompile(`(?m)^const goRelease = ".*"$`)

func moveTo(root, release string) error {
	if !version.IsValid(release) {
		return fmt.Errorf("%q is not a Go release", release)
	}
	path := filepath.Join(root, "cmd", "go2rust-rules", "release.go")
	src, err := os.ReadFile(path)
	if err != nil {
		return err
	}
	if n := len(goRelease.FindAll(src, -1)); n != 1 {
		return fmt.Errorf("%s declares goRelease %d times, not once", path, n)
	}
	src = goRelease.ReplaceAll(src, fmt.Appendf(nil, "const goRelease = %q", release))
	if err := os.WriteFile(path, src, 0o644); err != nil {
		return err
	}
	cmd := exec.Command("go", "mod", "edit", "-go="+strings.TrimPrefix(release, "go"))
	cmd.Dir = root
	if out, err := cmd.CombinedOutput(); err != nil {
		return fmt.Errorf("%s: %w: %s", cmd, err, out)
	}
	return nil
}
