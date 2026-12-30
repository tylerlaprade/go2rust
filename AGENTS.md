# Go2Rust Transpiler Project

The goal is one finished transpiler that does what the project first promised.

## Operating Rules

- **The output is for people.** go2rust exists so a team can move a Go codebase to Rust in one step, with the Rust doing exactly what the Go did on day one, and then refactor it into idiomatic Rust piece by piece. The generated Rust keeps the program's packages, types, functions, names and control flow, and reads as code a person can maintain. A design that trades readability for correctness defeats the project: an unreadable, correct translation is what compiling Go to LLVM already gives. (Tyler, Dec 10 2026, after a session started translating from SSA into flat blocks.)
- **go2rust is deterministic, and that's what makes it unique.** The same Go always gives the same Rust, from fixed rules a person can read. No model ever writes or rewrites the output, not even as an option, because anyone can already ask an AI to rewrite Go in Rust.
- **This project is a syntax translator, not a compiler.** The Rust says what the Go says. A rule in `rules/`, `facts/`, `order/` or `cmd/go2rust/` exists because some Go program prints a wrong answer, crashes, hangs or doesn't build without it, and its commit names that program. Make a program faster in `rt/`, or with a Rust attribute that leaves the statements unchanged. Never write the same Go two ways because one is faster.
- **One local rule per construct.** Go has about 25 keywords and a few dozen expression and statement forms. Each has one translation, written in [docs/translation_rules.md](docs/translation_rules.md), that is right wherever the construct appears. A fix that applies only when one construct appears inside another (an index inside a call inside a closure) is not a fix: it means a value has more than one Rust shape, and the shape is what gets fixed ([Shapes](docs/translation_rules.md#1-shapes)). Patching combinations never ends, because programs nest without limit. Passing fixtures one at a time with such patches is the same mistake as hand-writing the standard library, applied to every possible program.
- **A sum is written as the Go wrote it.** `x*x + y*y` becomes `((x * x) + (y * y))`. Go's compiler rounds some such sums once on ARM, so a floating-point result there can differ from Go's, usually in the last digit and by more where a later step magnifies it. Such a difference, in a program or in the translated standard library, is not a bug and gets no rule.
- Use Go's AST and `go/types` for analysis. Do not build parallel type inference from names, syntax shape, or generated Rust symptoms.
- The stdlib has a boundary: see [docs/stdlib_boundary.md](docs/stdlib_boundary.md). Source-tier packages the self-transpiled binary depends on (e.g., `go/types`, `go/ast`, `go/parser`) get transpiled like any other Go source. Do not hand-write Rust shims for them. Native-tier packages (`runtime`, `unsafe`, `sync/atomic`, `syscall`, `internal/bytealg`, and the rest of the runtime-bound layer) are hand-written Rust and are never source-transpiled.
- Every bug gets a minimal failing test first: a fixture under `tests/XFAIL/<name>/` or a focused Go test. Self-host failures are translator bugs, not infrastructure exceptions.
- Run tests before moving on. Use `tools/rules_fixtures.sh <fixture>` for focused fixtures, and the whole suite or `tools/rules_selfhost.sh` for broader validation.
- Never add generated files to `.gitignore`; fix the generator or output location.
- Keep test snapshots so a reader can see how a change affects the generated Rust. Check the change in the output before committing the affected `.rs` and `Cargo.toml` files. Regenerating an expectation doesn't show that the new output is right. Test `Cargo.lock` files stay ignored.
- Keep generated work temporary unless it is a test snapshot. Put self-transpile workspaces, Go build caches, and Cargo targets under temp directories and remove them after validation.
- Sort map keys before you generate output. Go's maps iterate in random order, so an unsorted one changes the output from run to run.
- Update `README.md` when adding support for new Go syntax features.
- Update `ROADMAP.md` after implementing features or making phase progress.
- Commit granularly. Code, generated snapshots, README/ROADMAP updates, and XFAIL auto-promotions belong together only when they describe the same passing feature.

## The Transpiler and the Old Code

The transpiler is `cmd/go2rust`, called the translator, with `rules/`, `facts/`, `order/` and `plain/`, above the runtime library in `rt/` (the crate `gort`). All translator work goes there. [docs/translation_rules.md](docs/translation_rules.md) is its specification, and the next section says how it holds values and how to test it.

`go/` is the translator it replaces, called the old translator. It gets no new work. The translator now does what a user needs from it, so `go/`, its tests and its rules will be deleted. [go/AGENTS.md](go/AGENTS.md) holds the rules for that folder, and none of them apply outside it.

Until then the `Old translator` workflow runs the fixtures through `go/`, in shards: once a day, and on a push that touches `go/`, `tests/`, `tests.bats`, `test.sh` or `go.mod`. The fixtures under `tests/` and `tests/XFAIL/` are run by both translators, so a new fixture also needs the old translator's files, or the `CI` workflow fails:

1. Run `./test.sh <name>`. It writes the fixture's `main.rs` and `Cargo.toml`. If the old translator passes the fixture, the run moves it out of `XFAIL/`. If not, the run reports a failure, which is expected, and the fixture stays in `XFAIL/`.
2. Commit the fixture's folder and `tests.bats` together. The test script updates the registration when it moves a fixture.

The `CI` workflow runs `tools/check_fixtures.py` on every push, which fails within seconds when a fixture has no entry in `tests.bats` or lacks either generated file. A fixture that the old translator passes but that was left in `XFAIL/` fails its shard of the `Old translator` workflow.

## The Translator

The translator writes one Rust crate for each Go package and one Rust type for each Go type.

- **Values.** Every Go value is a Rust `Copy` value, so a Go copy is a Rust copy. A pointer, string, slice, map, channel, function value or interface is an address into a heap that a garbage collector, Boehm GC, keeps alive ([docs/memory_model.md](docs/memory_model.md)). Go's values are not reference counted.
- **Variables.** A local is a plain `let mut` unless its address is taken or a closure shares it with assignments. Such a variable is a `Ptr<T>` to a variable of its own on the collector's heap (docs/translation_rules.md 1.2). The emitter applies that one rule to every program. It does not work out, variable by variable, whether a pointer outlives its function.
- **Rules and facts.** `rules/` holds one rule for each construct. A rule sees its own syntax node and the facts that `facts/` computed beforehand, and nothing else. The design tests in both packages fail when the emitter gains state, when the facts gain a kind, or when a rule function takes a flag or a parent. `order/` rewrites the Go first, so that calls run in gc's order.
- **The standard library** is translated from its Go source, apart from the packages `rules.NativePackage` lists, which `rt/src/native/` implements by hand. A map is Go's own `internal/runtime/maps`, translated, which the runtime calls through an adapter in `rt/adapters/` ([docs/stdlib_boundary.md](docs/stdlib_boundary.md)).

Testing the translator:

- **Go2rust and the programs it translates must run on every platform Go treats as first-class, including Windows.** Never assume Unix in a design, check or limit. Keep each system's implementation in one place behind a shared interface. The [README](README.md#supported-targets) lists the targets we support today.
- `tools/rules_fixtures.sh [fixture ...]` runs fixtures through the translator and compares each program's output with its `expected_output.txt`. It exits 1 when a fixture fails.
- **One translation builds on every target.** The translator loads the program once for each target in `ports.All()`, and `cmd/go2rust/targets.go` merges the results: an item whose text is the same everywhere is written once, and one that differs gets a `#[cfg]`. `rules/` knows nothing of targets, so a rule's output must not depend on what else is in the package: number and name things by their own declaration or file. The one exception is the number of a type declared in a function (`main.local·3`): gc counts those over the whole package and a program can print it, so it has to be gc's, and a file only one target has gives the items after it a `#[cfg]`.
- **A small program uses only Rust's library.** `plain/` decides over the whole program, on every target, whether it needs the runtime. When it doesn't, `plain/` exchanges what the rules wrote for standard Rust, from a short list with a test for each exchange. This is the one place where output depends on the rest of the program: a program is plain throughout or not at all. A check in `plain/` looks only at the place itself, never at what happens before or after it; refuse what that can't decide. The one exception is a function that can call itself, found from the names each function uses: Go stops one that never ends, and Rust may loop forever or need more stack than the system gives. Its `#![allow]` line names only the lints the program can set off, by one rule for each lint in `plain/lints.go`, and a program that sets off none has no such line. A program that comes out wrong becomes a folder in `cmd/go2rust/testdata/plain`.
- **The default output stands alone.** You can move it and build it without the go2rust checkout or cache. `cmd/go2rust/output.go` writes the module's packages by their Go paths and everything else under `vendor/`, with the runtime from the command's own embedded copy (`rt/embed.go`).
- **With `-cache`, the output depends on the cache.** The packages a program imports go in that folder instead of the output, so that the fixtures share one build of Go's library. The scripts and workflows use it.
- `tools/rules_cross.sh translate <dir>` writes a translation that can be moved to another system, and `tools/rules_cross.sh run <dir>` builds and runs it there. The cross-build jobs also compare Go positions before and after moving each executable and deleting its build directory (`tools/positions`).
- `tools/rules_std.sh` type-checks every standard library package a program can import, for all targets, apart from the few it names as missing, and fails when one of those compiles. A function the standard library declares without a body needs a version in `rt/src/native/`, and this finds the ones that have none.
- `tools/rules_selfhost.sh` checks that the translator built from its own Rust translation writes the same Rust as the Go-built one.
- `Translator` (`.github/workflows/rules.yml`) runs on pushes that can change the result. Linux runs the runtime and translator tests, `rules_std.sh`, `rules_selfhost.sh`, `rules_cross.sh` on amd64 and arm64, and every fixture. A push translates the Linux fixtures and the translator for Linux alone. `Translator daily` (`rules-daily.yml`) translates both for all targets.
- The same push checks that Windows on amd64 and arm64 writes the same Rust as Linux and runs the programs Linux translated. Both processors run the translator and runtime tests and a sample of fixtures in debug and release. `Windows fixtures` (`windows-fixtures.yml`) runs the full suites and self-hosting daily. `Standalone Windows programs` (`windows-portable.yml`) tests the executables on fresh runners on demand.
- `Translator on Mac` (`rules-mac.yml`) runs the tests and a short list of fixtures on both kinds of Mac, `rules_selfhost.sh` on Apple silicon for all targets, and `rules_cross.sh`: macOS must write the same Rust as Linux, and run Linux's. It runs once a day on `master`, on a pull request that changes the translator, and by hand. A newer run on the same branch cancels an unfinished older one. Starting this workflow by hand on a branch other than `master` moves self-translation to Ubuntu for all targets. `Mac fixtures` (`mac-fixtures.yml`) runs `rules_selfhost.sh` and every fixture on Apple silicon daily. `Intel Mac fixtures` (`intel-mac-fixtures.yml`) runs them on an Intel Mac three days a week. `Retry Mac fixtures` retries failed jobs of the scheduled `Mac fixtures` and `Translator daily` runs when GitHub never assigned them a runner.
- `Go truth` (`go-truth.yml`) runs when a fixture changes, and daily. `Guard` (`guard.yml`) runs on every push.
- Start any of these except `Guard` and `Retry Mac fixtures` by hand with `gh workflow run <file> -R tylerlaprade/go2rust`.
- **Each workflow runs once at a time on `master`.** A run that has started finishes, except in `Translator on Mac`. A newer push replaces the one waiting, so a commit's run can end as cancelled: `ci-wait` then follows the newer one. A run may therefore only be replaced by one that checks at least as much. A workflow that skips some pushes does it with `paths:`, never with a condition on a job, and a run that checks more than a push does is a workflow of its own.
- Go2rust shares 20 GitHub jobs with other repositories, so the workflows together start about 12 at most. Before adding a job or a shard, count them.
- Start a full run on all six targets, Windows fixtures or any job on a hosted Mac by hand only for the branch that lands next, or for a question that only that machine can answer. Run the Apple silicon tests on the local Mac with `heavy`, such as `heavy tools/rules_fixtures.sh <fixture> ...`, except the ones with big stacks or thousands of goroutines, which can freeze it. Start a full run on all targets only after rebasing onto every change due to land before yours. If you replace a run on a branch, cancel the old one as soon as you start its replacement.
- To run a workflow on Linux before a push to `master`, push the commit to a throwaway branch whose copy of the workflow names that branch, and delete the branch afterwards.

## Working Alongside Other Sessions

- Land every change to `master` with `cw land` in a workspace or `tools/land <commit hash> ...` in the shared copy. Name only the commits to land, in order. Never push directly to `master`. Land changes to the gate or its programs separately from other changes.
- **Track new work in GitHub issues** (`gh api repos/tylerlaprade/go2rust/issues`). Before starting something, check the open pull requests and issues, and claim an issue with a comment.
- Several sessions commit to `master`, so re-read `git log --oneline` after a pause. Build to what committed `HEAD` asserts, and check that your commit passes without another session's uncommitted edits.
- A build cache is safe to clear without asking anyone, whoever filled it: `go clean -cache` for `~/.cache/go-build`, and old Cargo targets. Caches rebuild themselves.

## Detailed Rules

- [docs/stdlib_boundary.md](docs/stdlib_boundary.md): which stdlib packages are transpiled from source and which are hand-written Rust, how a package's tier is decided, and the rules for native code and hooks.

See `README.md` and `ROADMAP.md` for current feature support, limitations, and planned optimizations.
