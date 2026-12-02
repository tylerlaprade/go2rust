# Test Suite

This directory contains all transpiler tests. Each directory containing a `main.go` file is a test case.

## Test Structure

### Working tests

These are tests for features that currently work:

```
tests/
└── hello_world/
    ├── main.go          # Go source
    └── main.rs          # Generated Rust (tracked in Git)
```

### XFAIL tests (expected failures)

These are tests for features not yet implemented:

```
tests/
└── XFAIL/
    ├── variable_declarations/
    │   └── main.go      # Go code using var/short declarations
    ├── pointers_basic/
    │   └── main.go      # Go code using pointers and structs
    └── methods/
        └── main.go      # Go code with method definitions
```

## How It Works

1. Each directory in `tests/` containing a `main.go` is a test case
2. The test transpiles all `.go` files in the directory
3. Generated `.rs` files are tracked in Git as examples
4. Runs both versions and compares outputs - they must match exactly

### Generated Rust on a machine other than CI's

Go's standard library differs from platform to platform, through build tags and constants such as `os.O_APPEND`, so the translation does too. The tracked `.rs` and `Cargo.toml` files are the translation for CI's platform, linux/amd64 (`GO2RUST_SNAPSHOT_GOOS` and `GO2RUST_SNAPSHOT_GOARCH` in `tests.bats`). On any other machine, such as a Mac, the harness translates each fixture twice: once for linux/amd64 into the fixture's directory, which refreshes the tracked files exactly as CI would, and once for the machine itself into the fixture's temp folder, with `go2rust --output-dir`, and that second translation is the one built and run. A run on a Mac leaves the tree clean unless the translator's output changed.

## XFAIL Auto-Promotion

XFAIL tests automatically promote to working tests when they start passing:

1. **Auto-detection**: `./test.sh` checks if XFAIL tests now transpile successfully
2. **Auto-promotion**: Passing XFAIL tests are moved from `tests/XFAIL/` to `tests/`
3. **Git diff catches changes**: CI will detect the moved files and require manual review
4. **Clear feedback**: You'll see "🎉 Promoting XFAIL test 'feature_name'" messages

This ensures new features are properly reviewed before being considered "working".

## Adding New Tests

### Working test

```sh
mkdir tests/my_feature
echo 'package main...' > tests/my_feature/main.go
# Test will be auto-discovered - no manual steps needed!
```

### XFAIL test (planned feature)

```sh
mkdir tests/XFAIL/my_future_feature
echo 'package main...' > tests/XFAIL/my_future_feature/main.go
# Test will show as "skip" until the feature is implemented
# When implemented, it will auto-promote to tests/
```

### Multi-file tests

For tests that require multiple Go files (e.g., testing function calls across files):

```sh
mkdir tests/my_feature
echo 'package main...' > tests/my_feature/lib.go   # Library functions
echo 'package main...' > tests/my_feature/main.go  # Main function that calls lib
# Test will be auto-discovered - no manual steps needed!
```

The test framework will:

1. Run `go run .` in the directory to get expected output
2. Transpile all `.go` files to Rust modules
3. Generate appropriate `main.rs` with module declarations
4. Create a `Cargo.toml` for the project
5. Run the Rust version and compare outputs

Example: `library_example` test demonstrates:

- Multiple Go files in the same package
- Function calls between files
- Proper module organization in Rust
- Automatic handling of `lib.go` → `lib_.rs` renaming to avoid Rust naming conflicts

## Running Tests

```sh
# Install BATS (one time)
brew install bats-core  # macOS
# or: npm install -g bats

# Run all tests (auto-discovers new tests)
./test.sh

# Run specific test
./test.sh
bats tests.bats --filter "hello_world"
```

### A program that does not exit 0

A program that ends with a panic nothing recovers exits with status 2. Name the status in the fixture's `.go2rust.toml`:

```toml
exit_status = "2"
```

The harness requires both programs to end with that status. The output is compared up to Go's goroutine trace: the first `goroutine N [...]` line and everything after it, and a `[signal ...]` line, are left out, because the translation cannot reproduce the trace. `expected_output.txt` holds the output without them.

### Bytes that are not valid UTF-8

Go strings hold any bytes, so a program can read an environment variable, an argument or a file name that is not valid UTF-8. Fixtures for those boundaries hand both programs the same raw bytes through `.go2rust.toml`, written as hex:

```toml
raw_env_hex = "GO2RUST_BAD=fa41"   # one environment variable
raw_argv_hex = "fa41"              # one command-line argument
raw_cwd_hex = "fa41"               # run in a private directory named cwd-<bytes>
raw_cwd_entry_hex = "fa54"         # an empty file of that name in that directory
raw_cwd_symlink_hex = "fe4c=fa54"  # a symlink in that directory, link=target
```

NUL is rejected everywhere, and `/` in a name. Passing and XFAIL fixtures run the same way: the helpers that set up the process live in `tests.bats`, and `tests/support/run_fixture.sh` and `tests/support/run_xfail_fixture.sh` both use them.

Some filesystems refuse file names that are not valid UTF-8; macOS's APFS is one. A fixture whose programs make such names, whether through `raw_cwd_hex` and its siblings or in their own code, says so:

```toml
non_utf8_file_names = "true"
```

Before running such a fixture, the harness tries once to create a directory with a non-UTF-8 name in the fixture's temp folder. Where the filesystem refuses it, Bats reports the fixture as skipped, with the filesystem's error as the reason, and `./test.sh` counts it under Skipped, apart from passing and XFAIL fixtures. Where the name is accepted, as on CI's Linux runners, the fixture runs in full.
