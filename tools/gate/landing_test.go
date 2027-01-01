package main

import (
	"encoding/json"
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"testing"
)

func commitTo(t *testing.T, repo, message string, files map[string]string, parents ...string) string {
	t.Helper()
	write(t, repo, files)
	git := func(input string, args ...string) string {
		t.Helper()
		cmd := exec.Command("git", args...)
		cmd.Dir, cmd.Stdin = repo, strings.NewReader(input)
		out, err := cmd.CombinedOutput()
		if err != nil {
			t.Fatalf("%v: %s", err, out)
		}
		return strings.TrimSpace(string(out))
	}
	git("", "add", "-A")
	text := "tree " + git("", "write-tree") + "\n"
	for _, p := range parents {
		text += "parent " + p + "\n"
	}
	who := "Example <example@example.org> 1234567890 +0000\n"
	return git(text+"author "+who+"committer "+who+"\n"+message+"\n", "hash-object", "-w", "-t", "commit", "--stdin")
}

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
		return commitTo(t, g.repo, "trial", files, parents...)
	}
	const file = "tools/gate/verdicts.tsv"
	const program = everydayPrograms + "/handwritten/hello/main.go"
	base := commit(map[string]string{file: "a\nb\n", libraryLimits: "x\t5\n", program: "package main"})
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
	for limits, want := range map[string]string{"x\t4\n": "judge", "x\t5\ny\t9\n": "judge", "x\t6\n": "refuse", "x\n": "refuse", "y\t5\n": "refuse", "": "refuse"} {
		check(commit(map[string]string{file: "a\nb\n", libraryLimits: limits}, base), want)
	}
	code := commit(map[string]string{file: "a\nb\n", libraryLimits: "x\t5\n", "rules/expr.go": "x"}, base)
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
  *commits/abc/status*)
    printf V >> "$MARK.log"
    if [ -f "$MARK.asked" ]; then echo "${AFTER:-success} https://github.com/tylerlaprade/go2rust/actions/runs/42"
    else touch "$MARK.asked"; [ -z "$BEFORE" ] || { touch "$MARK"; echo "$BEFORE https://github.com/tylerlaprade/go2rust/actions/runs/42"; }; fi ;;
  *actions/runs/42/force-cancel) printf C >> "$MARK.log"; echo cancelled-stale ;;
  *actions/runs/42\ --jq*) printf R >> "$MARK.log"; echo base ;;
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
	calls := map[string]string{"stale": "VDRBC", "advanced": "VDRBC", "first": "VDRRBRBV", "base": "VDRBRBRBV", "": "VDRBRBV", "waits": "VDRBRBV", "missing": "VDRBRBV", "approved": "VRRBV", "still waits": "VRRBV", "never": "VDRRRRC", "forbidden": "VDRRRRC", "login": "VDRRRRC"}
	for _, test := range []struct {
		from, to string
		exit     int
	}{
		{"unused", "first", 0}, {"unused", "base", 0}, {"unused", "never", 1}, {"unused", "forbidden", 1}, {"unused", "login", 1},
		{"", "", 0}, {"unused", "waits", 1}, {"unused", "missing", 1}, {"unused", "approved", 0}, {"unused", "still waits", 1}, {"base", "moved", 75}, {"base", "stale", 75}, {"unused", "advanced", 75}, {"abc", "other", 1}, {"42", "41", 1}, {"workflow_dispatch", "push", 1}, {"master", "another", 1}, {"gate.yml", "other.yml", 1}, {"success", "cancelled", 1}, {"success", "failure", 1},
	} {
		cmd := exec.Command("bash", "../land")
		expected := "base"
		if test.to == "stale" {
			expected = "previous"
		}
		mark := filepath.Join(t.TempDir(), "seen")
		cmd.Env = append(os.Environ(), "PATH="+bin+":"+os.Getenv("PATH"), "CW_WORKSPACE="+bin, "FAIL="+test.to, "MARK="+mark, "CW_LAND_BASE="+expected, "BEFORE=", "AFTER=", "TIP=", "RECEIPT="+strings.Replace(receipt, test.from, test.to, 1))
		switch test.to {
		case "waits":
			cmd.Env = append(cmd.Env, "AFTER=pending")
		case "missing":
			cmd.Env = append(cmd.Env, "AFTER=failure")
		case "approved":
			cmd.Env = append(cmd.Env, "BEFORE=success")
		case "still waits":
			cmd.Env = append(cmd.Env, "BEFORE=pending", "AFTER=pending")
		}
		if test.to == "advanced" {
			cmd.Env = append(cmd.Env, "TIP=next")
		}
		log, err := cmd.CombinedOutput()
		want := calls[test.to]
		if want == "" {
			want = "VDRBRB"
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
{"total_count":3,"jobs":[{"run_id":6,"name":"plan","conclusion":"success"},{"run_id":6,"name":"check (tests)","conclusion":"success"},{"run_id":6,"name":"verdict","conclusion":"success"}]}`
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

func TestAnApprovalOnAnOlderBaseStartsANewRun(t *testing.T) {
	bin := t.TempDir()
	write(t, bin, map[string]string{"git": "#!/bin/sh\nif [ \"$1\" = rev-parse ]; then echo abc; fi\n", "gh": `#!/bin/sh
case "$*" in
  *dispatches*) touch "$STARTED" ;;
  *commits/abc/status*) echo "success https://github.com/tylerlaprade/go2rust/actions/runs/42" ;;
  *git/ref/heads/master) printf '{"object":{"sha":"%s"}}' "$CW_LAND_BASE" ;;
  *actions/runs/42\ --jq*) echo older ;;
  *actions/runs/42) echo '{"id":42,"event":"workflow_dispatch","head_sha":"older","head_branch":"master","path":".github/workflows/gate.yml","status":"completed","conclusion":"success","display_title":"Gate abc"}' ;;
esac
`})
	for _, name := range []string{"git", "gh"} {
		if err := os.Chmod(filepath.Join(bin, name), 0o755); err != nil {
			t.Fatal(err)
		}
	}
	for base, starts := range map[string]bool{"older": false, "newer": true} {
		started := filepath.Join(t.TempDir(), "started")
		cmd := exec.Command("bash", "../land")
		cmd.Env = append(os.Environ(), "PATH="+bin+":"+os.Getenv("PATH"), "CW_WORKSPACE="+bin, "CW_LAND_BASE="+base, "STARTED="+started)
		log, err := cmd.CombinedOutput()
		_, missing := os.Stat(started)
		if (missing == nil) != starts || (err == nil) == starts {
			t.Errorf("on %s: %v, %s", base, err, log)
		}
	}
}

func TestOnlyAnotherSessionApprovesWhatWaits(t *testing.T) {
	const wrote, read = "11111111-2222-3333-4444-555555555555", "99999999-2222-3333-4444-555555555555"
	const signed = "Change\n\nAgent-Session-Id: " + wrote + "\n"
	commit := strings.Repeat("a", 40)
	for _, test := range []struct {
		name, commit, session, state string
		messages                     []string
		approved                     bool
	}{
		{"another session", commit, read, "pending", []string{signed, signed}, true},
		{"the session that wrote it", commit, wrote, "pending", []string{signed}, false},
		{"one of the sessions that wrote it", commit, read, "pending", []string{signed, signed + "Agent-Session-Id: " + read}, false},
		{"no session", commit, read, "pending", []string{"Change"}, false},
		{"no session beside one", commit, read, "pending", []string{signed, "Change"}, false},
		{"already passed", commit, read, "success", []string{signed}, false},
		{"refused", commit, read, "failure", []string{signed}, false},
		{"nothing to land", commit, read, "pending", nil, false},
		{"part of a commit", "aaaaaaa", read, "pending", []string{signed}, false},
		{"part of a session", commit, "99999999", "pending", []string{signed}, false},
	} {
		t.Run(test.name, func(t *testing.T) {
			bin := t.TempDir()
			compared := []map[string]any{}
			for i, message := range test.messages {
				compared = append(compared, map[string]any{"sha": fmt.Sprint(i), "commit": map[string]string{"message": message}})
			}
			commits, err := json.Marshal(map[string]any{"commits": compared})
			if err != nil {
				t.Fatal(err)
			}
			write(t, bin, map[string]string{"commits": string(commits), "gh": `#!/bin/sh
case "$*" in
  *commits/*/status*) printf '{"statuses":[{"context":"other","state":"pending"},{"context":"gate","state":"%s","target_url":"run"}]}' "$STATE" ;;
  *compare/master...*) cat "$BIN/commits" ;;
  *statuses/*state=success*target_url=run*) echo "$*" > "$BIN/posted" ;;
esac
`})
			if err := os.Chmod(filepath.Join(bin, "gh"), 0o755); err != nil {
				t.Fatal(err)
			}
			cmd := exec.Command("bash", "approve.sh", test.commit, test.session)
			cmd.Env = append(os.Environ(), "PATH="+bin+":"+os.Getenv("PATH"), "GITHUB_REPOSITORY=o/r", "STATE="+test.state, "BIN="+bin)
			log, err := cmd.CombinedOutput()
			_, missing := os.Stat(filepath.Join(bin, "posted"))
			if (err == nil) != test.approved || (missing == nil) != test.approved {
				t.Errorf("approved should be %t: %v, %s", test.approved, err, log)
			}
		})
	}
}

func TestMasterIsRedWhenItsNewestResultFailed(t *testing.T) {
	run := func(id int, event, conclusion string) string {
		return fmt.Sprintf(`{"id":%d,"html_url":"run%d","event":%q,"conclusion":%q}`, id, id, event, conclusion)
	}
	for _, test := range []struct {
		name string
		runs []string
		jobs string
		red  string
	}{
		{"it passed", []string{run(2, "push", "success"), run(1, "push", "failure")}, "", ""},
		{"it failed", []string{run(2, "push", "failure"), run(1, "push", "success")}, "", "run2\n"},
		{"it failed on its daily run", []string{run(2, "schedule", "failure"), run(1, "push", "success")}, "", "run2\n"},
		{"it ran out of time", []string{run(2, "push", "timed_out")}, "", "run2\n"},
		{"it failed before a run that was replaced", []string{run(2, "push", "cancelled"), run(1, "push", "failure")}, "0", "run1\n"},
		{"it passed before a run that was replaced", []string{run(2, "push", "cancelled"), run(1, "push", "success")}, "0", ""},
		{"a job of it hung", []string{run(2, "push", "cancelled"), run(1, "push", "success")}, "36", "run2\n"},
		{"a pull request failed", []string{run(2, "pull_request", "failure"), run(1, "push", "success")}, "", ""},
		{"it never ran", nil, "", ""},
		{"GitHub doesn't answer about a cancelled run", []string{run(2, "push", "cancelled")}, "", "stops"},
		{"GitHub doesn't answer", nil, "", "stops"},
		{"it ended in a way GitHub added since", []string{run(2, "push", "exploded")}, "", "stops"},
	} {
		for _, workflow := range []string{"rules.yml", "go-truth.yml", "release.yml", "slow-checks.yml"} {
			t.Run(test.name+" in "+workflow, func(t *testing.T) {
				bin := t.TempDir()
				answer := `{"workflow_runs":[` + strings.Join(test.runs, ",") + `]}`
				if test.runs == nil && test.red == "stops" {
					answer = ""
				}
				write(t, bin, map[string]string{"runs": answer, "jobs": test.jobs, "gh": `#!/bin/sh
case "$2" in
  *workflows/$WORKFLOW/*branch=master*) [ -s "$BIN/runs" ] && jq -r "$4" "$BIN/runs" ;;
  *workflows/*) ;;
  *runs/2/jobs*) [ -s "$BIN/jobs" ] && cat "$BIN/jobs" ;;
  *) exit 1 ;;
esac
`})
				if err := os.Chmod(filepath.Join(bin, "gh"), 0o755); err != nil {
					t.Fatal(err)
				}
				cmd := exec.Command("bash", "red.sh")
				cmd.Env = append(os.Environ(), "PATH="+bin+":"+os.Getenv("PATH"), "GITHUB_REPOSITORY=o/r", "BIN="+bin, "WORKFLOW="+workflow)
				out, err := cmd.Output()
				if test.red == "stops" {
					if err == nil {
						t.Errorf("it went on and printed %q", out)
					}
				} else if err != nil || string(out) != test.red {
					t.Errorf("it printed %q, want %q: %v", out, test.red, err)
				}
			})
		}
	}
}

func TestAYesFollowsTheSameChange(t *testing.T) {
	const reader = "99999999-2222-3333-4444-555555555555"
	const larger, fails, changes, judged = "makes a program larger", "would land while master fails", "changes the gate", "was judged more than once"
	repo := t.TempDir()
	git := func(dir string, args ...string) {
		t.Helper()
		cmd := exec.Command("git", args...)
		cmd.Dir = dir
		if out, err := cmd.CombinedOutput(); err != nil {
			t.Fatalf("%v: %s", err, out)
		}
	}
	git(repo, "init", "-q")
	first := map[string]string{"a.go": "one\n\ttwo\nthree\n", "b.bin": "\x00\x01", "other": "x"}
	moved := map[string]string{"a.go": first["a.go"], "b.bin": first["b.bin"], "other": "y"}
	change := map[string]string{"a.go": "one\n\ttwo\nthree\nfour\n", "b.bin": "\x00\x02"}
	older := commitTo(t, repo, "older", first)
	approved := commitTo(t, repo, "change", change, older)
	master := commitTo(t, repo, "master", moved, older)
	same := commitTo(t, repo, "change", change, master)
	reworded := commitTo(t, repo, "another reason", change, master)
	further := commitTo(t, repo, "change", map[string]string{"a.go": "one\n\ttwo\nthree\nfour\nfive\n"}, master)
	indented := commitTo(t, repo, "change", map[string]string{"a.go": "one\n\ttwo\nthree\n\tfour\n"}, master)
	binary := commitTo(t, repo, "change", map[string]string{"a.go": change["a.go"], "b.bin": "\x00\x03"}, master)
	landed := commitTo(t, repo, "reverted", first, approved)
	again := commitTo(t, repo, "change", change, landed)
	followed := commitTo(t, repo, "reverted", moved, same)
	third := commitTo(t, repo, "change", change, followed)
	write(t, repo, moved)

	verdict, err := filepath.Abs("verdict.sh")
	if err != nil {
		t.Fatal(err)
	}
	for _, test := range []struct {
		name, base, commit, scope, result, attempt string
		grew, asked, red                           string
		state, says, since                         string
	}{
		{"nothing to ask", master, same, "code", "success", "1", "", "", "success", "success", "Passed", ""},
		{"documents", master, same, "docs", "success", "1", "", "", "failure", "success", "Passed", ""},
		{"documents that fail a check", master, same, "docs", "failure", "1", "", "", "success", "failure", "Refused", ""},
		{"documents that nothing checked", master, same, "docs", "skipped", "1", "", "", "success", "failure", "Refused", ""},
		{"its files may not land together", master, same, "", "skipped", "1", "", "", "success", "failure", "Refused", ""},
		{"a part refused it", master, same, "code", "failure", "1", "true", larger, "success", "failure", "Refused", ""},
		{"it grew", master, same, "code", "success", "1", "true", "", "success", "pending", larger, ""},
		{"it changes the gate", master, same, "judge", "success", "1", "", "", "failure", "pending", changes, ""},
		{"it was judged again", master, same, "code", "success", "2", "", "", "success", "pending", judged, ""},
		{"master began to fail", master, same, "code", "success", "1", "", "", "failure", "pending", fails, ""},
		{"nobody can tell whether master fails", master, same, "code", "success", "1", "", "", "", "", "", ""},
		{"it grew and has a yes for that", master, same, "code", "success", "1", "true", larger, "success", "success", reader, ""},
		{"it changes the gate and has a yes for that", master, same, "judge", "success", "1", "", changes, "success", "pending", changes, ""},
		{"master fails and it has a yes for that", master, same, "code", "success", "1", "", fails, "failure", "pending", fails, ""},
		{"it was judged again and has a yes for that", master, same, "code", "success", "2", "", judged, "success", "pending", judged, ""},
		{"it grew while master fails and has a yes for both", master, same, "code", "success", "1", "true", fails + ", " + larger, "failure", "pending", fails + ", " + larger, ""},
		{"it has a yes for more than it needs", master, same, "code", "success", "1", "true", fails + ", " + larger, "success", "success", reader, ""},
		{"it has a yes only for landing while master fails", master, same, "code", "success", "1", "true", fails, "success", "pending", larger, ""},
		{"master began to fail after the yes", master, same, "code", "success", "1", "true", larger, "failure", "pending", fails + ", " + larger, ""},
		{"its message changed after the yes", master, reworded, "code", "success", "1", "true", larger, "success", "pending", larger, ""},
		{"it went further after the yes", master, further, "code", "success", "1", "true", larger, "success", "pending", larger, ""},
		{"only its indentation changed after the yes", master, indented, "code", "success", "1", "true", larger, "success", "pending", larger, ""},
		{"only a binary file changed after the yes", master, binary, "code", "success", "1", "true", larger, "success", "pending", larger, ""},
		{"it landed with its yes and was taken out", landed, again, "code", "success", "1", "true", larger, "success", "pending", larger, ""},
		{"it landed on that yes and was taken out", followed, third, "code", "success", "1", "true", larger, "success", "pending", larger, ""},
		{"it was judged again after the yes, for more reasons", master, same, "code", "success", "1", "true", larger, "success", "pending", larger, "Waits for a yes, because it " + fails + ", " + larger},
		{"it was refused after the yes", master, same, "code", "success", "1", "true", larger, "success", "pending", larger, "Refused"},
	} {
		t.Run(test.name, func(t *testing.T) {
			bin, checkout := t.TempDir(), filepath.Join(t.TempDir(), "checkout")
			git(repo, "update-ref", "refs/heads/base", test.base)
			git(repo, "clone", "-q", "--depth=1", "--branch=base", "file://"+filepath.ToSlash(repo), checkout)
			runs, err := json.Marshal(map[string]any{"workflow_runs": []map[string]any{
				{"display_title": "Approve " + approved},
				{"display_title": "Approve " + strings.Repeat("0", 40) + " by " + reader},
				{"display_title": "Approve " + approved + " by " + reader},
			}})
			if err != nil {
				t.Fatal(err)
			}
			var statuses []map[string]string
			for _, says := range []string{test.since, "Approved by session " + reader, "Waits for a yes, because it " + test.asked} {
				if says != "" {
					statuses = append(statuses, map[string]string{"context": "gate", "description": says})
				}
			}
			asked, err := json.Marshal(statuses)
			if err != nil {
				t.Fatal(err)
			}
			write(t, bin, map[string]string{"approvals": string(runs), "asked": string(asked), "gh": `#!/bin/sh
case "$2" in
  *workflows/approve.yml/*branch=master*status=success*) jq -r "$4" "$BIN/approvals" ;;
  *workflows/rules.yml/*) [ -n "$RED" ] && echo "1 $RED url" ;;
  *workflows/*) ;;
  *commits/*/statuses*) jq -r "$4" "$BIN/asked" ;;
  */statuses/$COMMIT) echo "$6|$8" > "$BIN/posted" ;;
  *) exit 1 ;;
esac
`})
			if err := os.Chmod(filepath.Join(bin, "gh"), 0o755); err != nil {
				t.Fatal(err)
			}
			plan := "success"
			if test.scope == "" {
				plan = "failure"
			}
			cmd := exec.Command("bash", verdict, test.commit)
			cmd.Dir = checkout
			cmd.Env = append(os.Environ(), "PATH="+bin+":"+os.Getenv("PATH"), "BIN="+bin, "RED="+test.red, "COMMIT="+test.commit,
				"GITHUB_REPOSITORY=o/r", "GITHUB_EVENT_NAME=workflow_dispatch", "GITHUB_RUN_ATTEMPT="+test.attempt, "GITHUB_RUN_ID=1", "GITHUB_SERVER_URL=url", "GITHUB_STEP_SUMMARY="+filepath.Join(bin, "summary"),
				"POST=true", "PLAN="+plan, "SCOPE="+test.scope, "RESULT="+test.result, "REUSED=", "LARGER="+test.grew)
			log, err := cmd.CombinedOutput()
			if passes := test.state == "success" || test.state == "pending"; (err == nil) != passes {
				t.Errorf("it passes should be %t: %v, %s", passes, err, log)
			}
			posted, err := os.ReadFile(filepath.Join(bin, "posted"))
			state, says, _ := strings.Cut(strings.TrimSpace(string(posted)), "|")
			if (err == nil) != (test.state != "") || state != "state="+test.state && test.state != "" || !strings.Contains(says, test.says) {
				t.Errorf("it posted %q, want %s with %q: %s", posted, test.state, test.says, log)
			}
		})
	}
}
