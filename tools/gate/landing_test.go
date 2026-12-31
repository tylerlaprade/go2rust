package main

import (
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"testing"
)

func TestLandingBoundary(t *testing.T) {
	g := gate{repo: t.TempDir()}
	git := func(args ...string) string {
		t.Helper()
		text, err := g.git(args...)
		if err != nil {
			t.Fatal(err)
		}
		return text
	}
	git("init", "-q")
	commit := func(files map[string]string, parents ...string) string {
		t.Helper()
		write(t, g.repo, files)
		git("add", "-A")
		text := "tree " + git("write-tree") + "\n"
		for _, p := range parents {
			text += "parent " + p + "\n"
		}
		who := "Example <example@example.org> 1234567890 +0000\n"
		cmd := exec.Command("git", "hash-object", "-w", "-t", "commit", "--stdin")
		cmd.Dir = g.repo
		cmd.Stdin = strings.NewReader(text + "author " + who + "committer " + who + "\ntrial\n")
		out, err := cmd.CombinedOutput()
		if err != nil {
			t.Fatalf("%v: %s", err, out)
		}
		return strings.TrimSpace(string(out))
	}
	const file = "tools/gate/verdicts.tsv"
	const program = everydayPrograms + "/handwritten/hello/main.go"
	base := commit(map[string]string{file: "a\nb\n", program: "package main"})
	check := func(to, want string) {
		t.Helper()
		got, err := g.plan(base, to)
		if err != nil {
			got = "refuse"
		}
		if got != want {
			t.Fatalf("%s: got %q (%v), want %q", to, got, err, want)
		}
	}
	check(commit(map[string]string{program: ""}, base), "refuse")
	if err := os.Remove(filepath.Join(g.repo, program)); err != nil {
		t.Fatal(err)
	}
	check(commit(nil, base), "refuse")
	check(commit(map[string]string{program: "package main", everydayPrograms + "/handwritten/new/main.go": "package main"}, base), "judge")
	if err := os.Remove(filepath.Join(g.repo, everydayPrograms, "handwritten/new/main.go")); err != nil {
		t.Fatal(err)
	}
	gateChange := commit(map[string]string{file: "a\nb\nc\n"}, base)
	check(gateChange, "judge")
	check(commit(map[string]string{file: "a\nb\n", ".github/workflows/approve.yml": "x"}, base), "judge")
	if err := os.Remove(filepath.Join(g.repo, ".github/workflows/approve.yml")); err != nil {
		t.Fatal(err)
	}
	for _, text := range []string{"", "a\n", "b\na\n"} {
		check(commit(map[string]string{file: text}, base), "refuse")
	}
	code := commit(map[string]string{file: "a\nb\n", "rules/expr.go": "x"}, base)
	check(code, "code")
	check(commit(map[string]string{file: "a\nb\nc\n"}, code), "refuse")
	check(commit(nil, base), "refuse")
	check(commit(map[string]string{"tools/land": "change in merge"}, code, gateChange), "refuse")
	check(commit(map[string]string{"rules/a\nb.go": "changed"}, gateChange), "refuse")
}

func TestLandingReceipt(t *testing.T) {
	bin := t.TempDir()
	write(t, bin, map[string]string{"git": "#!/bin/sh\nif [ \"$1\" = rev-parse ]; then echo abc; fi\n", "sleep": "#!/bin/sh\nexit 0\n", "gh": `#!/bin/sh
case "$*" in
  *dispatches*) printf D >> "$MARK.log"; echo 42 ;;
  *git/ref/heads/master)
    printf B >> "$MARK.log"
    if [ "$FAIL" = base ] && [ -f "$MARK.done" ] && [ ! -f "$MARK.retry" ]; then touch "$MARK.retry"; echo 'gh: failure (HTTP 503)' >&2; exit 1; fi
    printf '{"object":{"sha":"%s"}}\n' "${TIP:-base}" ;;
  *actions/runs/42/force-cancel) printf C >> "$MARK.log"; echo cancelled-stale ;;
  *)
    printf R >> "$MARK.log"
    case "$FAIL" in
      first) if [ ! -f "$MARK.retry" ]; then touch "$MARK.retry"; echo 'gh: Not Found (HTTP 404)' >&2; exit 1; fi ;;
      never) echo 'error connecting to api.github.com' >&2; exit 1 ;;
      forbidden) echo 'gh: Forbidden (HTTP 403)' >&2; exit 1 ;;
      login) echo 'To get started with GitHub CLI, please run: gh auth login' >&2; exit 4 ;;
    esac
    if [ -f "$MARK" ]; then touch "$MARK.done"; echo "$RECEIPT"; else touch "$MARK"; echo '{"status":"queued","head_sha":"base","display_title":"Gate"}'; fi ;;
esac
`})
	for _, name := range []string{"git", "gh", "sleep"} {
		if err := os.Chmod(filepath.Join(bin, name), 0755); err != nil {
			t.Fatal(err)
		}
	}
	receipt := `{"id":42,"event":"workflow_dispatch","head_sha":"base","head_branch":"master","path":".github/workflows/gate.yml","status":"completed","conclusion":"success","display_title":"Gate abc"}`
	calls := map[string]string{"stale": "DRBC", "advanced": "DRBC", "first": "DRRBRB", "base": "DRBRBRB", "never": "DRRRRC", "forbidden": "DRRRRC", "login": "DRRRRC"}
	for _, test := range []struct {
		from, to string
		exit     int
	}{
		{"unused", "first", 0}, {"unused", "base", 0}, {"unused", "never", 1}, {"unused", "forbidden", 1}, {"unused", "login", 1},
		{"", "", 0}, {"base", "moved", 75}, {"base", "stale", 75}, {"unused", "advanced", 75}, {"abc", "other", 1}, {"42", "41", 1}, {"workflow_dispatch", "push", 1}, {"master", "another", 1}, {"gate.yml", "other.yml", 1}, {"success", "cancelled", 1}, {"success", "failure", 1},
	} {
		cmd := exec.Command("bash", "../land")
		expected := "base"
		if test.to == "stale" {
			expected = "previous"
		}
		mark := filepath.Join(t.TempDir(), "seen")
		cmd.Env = append(os.Environ(), "PATH="+bin+":"+os.Getenv("PATH"), "CW_WORKSPACE="+bin, "FAIL="+test.to, "MARK="+mark, "CW_LAND_BASE="+expected, "RECEIPT="+strings.Replace(receipt, test.from, test.to, 1))
		if test.to == "advanced" {
			cmd.Env = append(cmd.Env, "TIP=next")
		}
		log, err := cmd.CombinedOutput()
		want := calls[test.to]
		if want == "" {
			want = "DRBRB"
		}
		if got, readErr := os.ReadFile(mark + ".log"); readErr != nil || string(got) != want {
			t.Errorf("%s: calls %q, want %q: %v %s", test.to, got, want, readErr, log)
		}
		if cmd.ProcessState == nil || cmd.ProcessState.ExitCode() != test.exit {
			t.Errorf("receipt with %s: %v, %s", test.to, err, log)
		}
	}
}

func TestOnlyReuseTheCompleteRunFromTheSameBase(t *testing.T) {
	const full = `{"id":6,"event":"workflow_dispatch","html_url":"url","status":"completed","conclusion":"success","head_branch":"master","head_sha":"base","display_title":"Gate candidate","path":".github/workflows/gate.yml"}
{"total_count":3,"jobs":[{"run_id":6,"name":"plan","conclusion":"success"},{"run_id":6,"name":"check (tests)","conclusion":"success"},{"run_id":6,"name":"gate","conclusion":"success"}]}`
	for _, change := range [][2]string{
		{"", ""}, {"candidate", "older"}, {"base", "other"}, {"master", "branch"}, {"gate.yml", "other.yml"}, {"workflow_dispatch", "push"}, {`:"url"`, `:"other"`}, {"completed", "queued"}, {"success", "failure"}, {`"total_count":3`, `"total_count":4`}, {"tests", "other"}, {`"run_id":6`, `"run_id":7`}, {`"plan","conclusion":"success"`, `"plan","conclusion":"skipped"`},
	} {
		cmd := exec.Command("jq", "-es", "--arg", "candidate", "candidate", "--arg", "base", "base", "--arg", "url", "url", "--argjson", "parts", `["tests"]`, "-f", "receipt.jq")
		cmd.Stdin = strings.NewReader(strings.Replace(full, change[0], change[1], 1))
		out, err := cmd.CombinedOutput()
		if cmd.ProcessState == nil || cmd.ProcessState.ExitCode() > 1 || (err == nil) != (change[0] == "") {
			t.Errorf("receipt %q: %v, %s", change, err, out)
		}
	}
}
