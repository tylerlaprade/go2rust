#!/usr/bin/env bash
set -euo pipefail
tools/retry.sh go mod download
tools/retry.sh /home/linuxbrew/.linuxbrew/bin/brew install -q shellcheck
tools/retry.sh curl -fsSL -o "$HOME/.shellcheckrc" https://raw.githubusercontent.com/tylerlaprade/dotfiles/master/.shellcheckrc
failed=()
names=$(git ls-files '*.go' | cut -d/ -f1 | grep -vxE 'go|go_input|tests' | sort -u)
mapfile -t folders <<<"$names"
if ! unformatted=$(gofmt -l "${folders[@]}") || [[ -n "$unformatted" ]]; then
    failed+=("gofmt -w $unformatted")
fi
commit=$(git rev-parse HEAD)
tools/retry.sh git fetch -q --no-tags --unshallow --filter=blob:none origin "$commit"
go run ./tools/go-truth -lists || failed+=("the lists of fixtures")
git ls-files -z '*.sh' | xargs -0 /home/linuxbrew/.linuxbrew/bin/shellcheck || failed+=(ShellCheck)
printf './%s/...\n' "${folders[@]}" | xargs go vet || failed+=("go vet")
python3 -m unittest discover -s tools -p 'test_*.py' || failed+=("the tools' Python tests")
go test ./tools/emitted-rust ./tools/clashing-names ./tools/program-size || failed+=("the tools' Go tests")
go test ./cmd/go2rust -run 'TestFirstClassPorts|TestReadmeTargets' || failed+=("first-class Go ports and the README")
go run ./tools/emitted-rust -run || failed+=("the committed Rust for the readable programs")
if (( ${#failed[@]} )); then
    printf 'Failed: %s\n' "${failed[@]}" | tee -a "${GITHUB_STEP_SUMMARY:?}"
    exit 1
fi
