# Fixtures

Each folder here holds one Go program, and the program's translation has to do what the program does. A fixture is a folder with two files:

- `main.go`, the program. It can have more Go files, packages in folders of their own, and a `go.mod`.
- `expected_output.txt`, what the program prints when real Go runs it.

`tools/rules_fixtures.sh` finds every fixture by itself, translates it, builds the Rust, runs it and compares what it prints with `expected_output.txt`. `tools/go-truth` runs the Go programs and checks that each `expected_output.txt` is what Go prints. The translated Rust is written to a temporary folder and is not committed.

## Adding a fixture

```sh
mkdir tests/my_feature
$EDITOR tests/my_feature/main.go
touch tests/my_feature/expected_output.txt
go run ./tools/go-truth -write tests/my_feature
tools/rules_fixtures.sh my_feature
```

`go-truth -write` runs the program with real Go and writes what it prints into `expected_output.txt`. The first time, it also reports the difference from the empty file and exits 1. The program must print the same thing on every run, on every machine.

To find a bug's cause, write the smallest program that shows it. The fixture then fails until the translator is fixed, and both land together.

## Running fixtures

```sh
tools/rules_fixtures.sh                # every fixture
tools/rules_fixtures.sh hello_world    # one fixture
go run ./tools/go-truth                # every expected output, against Go
```

## A program that reads its input

A fixture's `stdin.txt` is given to the program as its standard input.

## A program that does not exit 0

A program that ends with a panic nothing recovers exits with status 2. Name the status in the fixture's `.go2rust.toml`:

```toml
exit_status = "2"
```

Both programs must end with that status. The output is compared up to Go's goroutine trace: the first `goroutine N [...]` line and everything after it, and a `[signal ...]` line, are left out. `expected_output.txt` holds the output without them.

## Bytes that are not valid UTF-8

Go strings hold any bytes, so a program can read an environment variable, an argument or a file name that is not valid UTF-8. Fixtures for those give both programs the same raw bytes through `.go2rust.toml`, written as hex:

```toml
raw_env_hex = "GO2RUST_BAD=fa41"   # one environment variable
raw_argv_hex = "fa41"              # one command-line argument
raw_cwd_hex = "fa41"               # run in a private directory named cwd-<bytes>
raw_cwd_entry_hex = "fa54"         # an empty file of that name in that directory
raw_cwd_symlink_hex = "fe4c=fa54"  # a symlink in that directory, link=target
```

Some filesystems refuse file names that are not valid UTF-8, and macOS's APFS is one. A fixture whose programs make such names is listed in `tools/go-truth/skipped.txt`, with the reason, and runs on Linux.

## Commands on the PATH

`controlled_path_lookup = true` runs the program with two folders of known commands in front of its `PATH`, for programs that look commands up.
