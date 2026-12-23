# Go2Rust Transpiler Project

## Operating Rules

- Take the time needed to understand the code before changing it.
- **The output is for people.** go2rust exists so a team can move a Go codebase to Rust in one step, with the Rust doing exactly what the Go did on day one, and then refactor it into idiomatic Rust piece by piece. The generated Rust keeps the program's packages, types, functions, names and control flow, and reads as code a person can maintain. A design that trades readability for correctness defeats the project: an unreadable, correct translation is what compiling Go to LLVM already gives. (Tyler, Dec 10 2026, after a session started translating from SSA into flat blocks.)
- This project is a syntax translator, not a compiler. Preserve source behavior; do not optimize unless the current code already has a specific local rule for it.
- **One local rule per construct.** Go has about 25 keywords and a few dozen expression and statement forms. Each has one translation, written in [docs/translation_rules.md](docs/translation_rules.md), that is right wherever the construct appears. A fix that applies only when one construct appears inside another (an index inside a call inside a closure) is not a fix: it means a value has more than one Rust shape, and the shape is what gets fixed ([docs/core_model.md](docs/core_model.md)). Patching combinations never ends, because programs nest without limit. Passing fixtures one at a time with such patches is the same mistake as hand-writing the standard library, applied to every possible program.
- Use Go's AST and `go/types` for analysis. Do not build parallel type inference from names, syntax shape, or generated Rust symptoms.
- The stdlib has a boundary: see [docs/stdlib_boundary.md](docs/stdlib_boundary.md). Source-tier packages the self-transpiled binary depends on (e.g., `go/types`, `go/ast`, `go/parser`) get transpiled like any other Go source. Do not hand-write Rust shims for them — see Self-Hosting → "Strategy: Transpile stdlib, don't bridge it". Native-tier packages (`runtime`, `unsafe`, `sync/atomic`, `syscall`, `internal/bytealg`, and the rest of the runtime-bound layer) are hand-written Rust and are never source-transpiled.
- Every bug gets a minimal failing test first: a fixture under `tests/XFAIL/<name>/` or a focused `go/*_test.go` case. Self-host failures are translator bugs, not infrastructure exceptions.
- Run tests before moving on. Use `./test.sh <fixture>` for focused fixtures and `./test.sh` or the relevant self-host gate for broader validation.
- Never add generated files to `.gitignore`; fix the generator or output location.
- Preserve generated test snapshots (`.rs`, `Cargo.toml`) when a translator change affects them. Test `Cargo.lock` files stay ignored.
- Keep generated work temporary unless it is a test snapshot. Put self-transpile workspaces, Go build caches, and Cargo targets under temp directories and remove them after validation.
- Keep output deterministic. Sort map keys before generating output.
- Update `README.md` when adding support for new Go syntax features.
- Update `ROADMAP.md` after implementing features or making phase progress.
- Commit granularly. Code, generated snapshots, README/ROADMAP updates, and XFAIL auto-promotions belong together only when they describe the same passing feature.

## Two Translators

This repository holds two translators, and most of this file was written for the first. Before changing anything, find out which one the task is about.

- **The old translator** is `go/`. It builds as `./go2rust`, `./test.sh` runs the fixtures through it, and the `Old translator` workflow runs that suite in shards: once a day, and on a push that touches `go/`, `tests/`, `tests.bats`, `test.sh` or `go.mod`. The sections below on its core model, the codebase map, type info, the test workflow and self-hosting describe it.
- **The rule emitter** is `cmd/go2rust-rules`, with `rules/`, `facts/` and `order/`, above the runtime library in `rt/` (the crate `gort`). Every translator change since December 10, 2026 has gone into it. [docs/translation_rules.md](docs/translation_rules.md) is its specification, and the next section says how it holds values and how to test it.

The fixtures under `tests/` and `tests/XFAIL/` are run by both, so a fixture added for the rule emitter also needs the old translator's files, or the `CI` workflow fails:

1. Run `./test.sh <name>`. It writes the fixture's `main.rs` and `Cargo.toml`. If the old translator passes the fixture, the run moves it out of `XFAIL/`. If not, the run reports a failure, which is expected, and the fixture stays in `XFAIL/`.
2. Commit the fixture's folder and `tests.bats` together. The test script updates the registration when it moves a fixture.

The `CI` workflow runs `tools/check_fixtures.py` on every push, which fails within seconds when a fixture has no entry in `tests.bats` or lacks either generated file. A fixture that the old translator passes but that was left in `XFAIL/` fails its shard of the `Old translator` workflow.

## Rule Emitter

The rule emitter writes one Rust crate for each Go package and one Rust type for each Go type.

- **Values.** Every Go value is a Rust `Copy` value, so a Go copy is a Rust copy. A pointer, string, slice, map, channel, function value or interface is an address into a heap that a garbage collector, Boehm GC, keeps alive ([docs/memory_model.md](docs/memory_model.md)). Go's values are not reference counted.
- **Variables.** A local is a plain `let mut` unless its address is taken or a closure shares it with assignments. Such a variable is a `Ptr<T>` to a variable of its own on the collector's heap (docs/translation_rules.md 1.2). The emitter applies that one rule to every program. It does not work out, variable by variable, whether a pointer outlives its function.
- **Rules and facts.** `rules/` holds one rule for each construct. A rule sees its own syntax node and the facts that `facts/` computed beforehand, and nothing else. The design tests in both packages fail when the emitter gains state, when the facts gain a kind, or when a rule function takes a flag or a parent. `order/` rewrites the Go first, so that calls run in gc's order.
- **The standard library** is translated from its Go source, apart from the packages `rules.NativePackage` lists, which `rt/src/native/` implements by hand. A map is Go's own `internal/runtime/maps`, translated, which the runtime calls through an adapter in `rt/adapters/` ([docs/stdlib_boundary.md](docs/stdlib_boundary.md)).

Testing the rule emitter:

- **Go2rust and the programs it translates must run on every platform Go treats as first-class, including Windows.** Never assume Unix in a design, check or limit. Keep each system’s implementation in one place behind a shared interface. The [README](README.md#supported-targets) lists the targets we support today.
- `tools/rules_fixtures.sh [fixture ...]` runs fixtures through the rule emitter and compares each program's output with its `expected_output.txt`. It exits 1 when a fixture fails.
- **One translation builds on every target.** The translator loads the program once for each target in `ports.All()`, and `cmd/go2rust-rules/targets.go` merges the results: an item whose text is the same everywhere is written once, and one that differs gets a `#[cfg]`. `rules/` knows nothing of targets, so a rule's output must not depend on what else is in the package: number and name things by their own declaration or file.
- `tools/rules_cross.sh translate <dir>` writes a translation that can be moved to another system, and `tools/rules_cross.sh run <dir>` builds and runs it there. The cross-build jobs also compare Go positions before and after moving each executable and deleting its build directory (`tools/positions`).
- `tools/rules_std.sh` type-checks every standard library package a program can import, for all targets, apart from the few it names as missing, and fails when one of those compiles. A function the standard library declares without a body needs a version in `rt/src/native/`, and this finds the ones that have none.
- `tools/rules_selfhost.sh` checks that the translator built from its own Rust translation writes the same Rust as the Go-built one.
- `Rule emitter` (`.github/workflows/rules.yml`) runs on pushes that can change the result. Linux runs the runtime and translator tests, `rules_std.sh`, `rules_selfhost.sh`, `rules_cross.sh` on amd64 and arm64, and every fixture. A push translates the Linux fixtures and the translator for Linux alone. `Rule emitter daily` (`rules-daily.yml`) translates both for all targets.
- The same push checks that Windows on amd64 and arm64 writes the same Rust as Linux and runs the programs Linux translated. Both processors run the translator and runtime tests and a sample of fixtures in debug and release. `Windows fixtures` (`windows-fixtures.yml`) runs the full suites and self-hosting daily. `Standalone Windows programs` (`windows-portable.yml`) tests the executables on fresh runners on demand.
- `Rule emitter on Mac` (`rules-mac.yml`) runs the tests and a short list of fixtures on both kinds of Mac, `rules_selfhost.sh` on Apple silicon for all targets, and `rules_cross.sh`: macOS must write the same Rust as Linux, and run Linux's. `Mac fixtures` (`mac-fixtures.yml`) runs `rules_selfhost.sh` and every fixture on Apple silicon four days a week, and `Intel Mac fixtures` (`intel-mac-fixtures.yml`) on an Intel Mac the other three.
- `Go truth` (`go-truth.yml`) runs when a fixture changes, and daily. `Guard` (`guard.yml`) runs on every push.
- Start any of these except `Guard` by hand with `gh workflow run <file> -R tylerlaprade/go2rust`.
- **Each workflow runs once at a time on `master`.** A run that has started finishes. A newer push replaces the one waiting, so a commit's run can end as cancelled: `ci-wait` then follows the newer one. A run may therefore only be replaced by one that checks at least as much. A workflow that skips some pushes does it with `paths:`, never with a condition on a job, and a run that checks more than a push does is a workflow of its own.
- Go2rust shares 20 GitHub jobs with other repositories, so the workflows together start about 12 at most. Before adding a job or a shard, count them.
- To run a workflow on Linux before a push to `master`, push the commit to a throwaway branch whose copy of the workflow names that branch, and delete the branch afterwards.

## Core Model of the Old Translator

The old translator turns Go into conservative Rust using wrapper handles for Go value semantics:

- Single-threaded code uses `Rc<RefCell<Option<T>>>`.
- Concurrent code uses `Arc<GoCell<Option<T>>>`. `GoCell` is std's `Mutex` without poisoning, and it reports a goroutine that waits on Go's synchronization while holding a cell.
- Concurrency detection is driven by goroutines, channels, and async stdlib operations.
- [docs/core_model.md](docs/core_model.md) is the model this is moving to, and its rule: generated code holds a cell for one read or one write and runs nothing else meanwhile. Fix a construct that breaks the rule in its emitter, not program by program.

Variables, parameters, returns, and fields are wrapped because Go allows taking the address of any variable, including parameters. Correctness and a uniform model matter more than early specialization.

| Go Type | Rust Shape |
| --- | --- |
| `*T` | `Arc<GoCell<Option<T>>>` / `Rc<RefCell<Option<T>>>` |
| `[]T` | `Arc<GoCell<Vec<T>>>` / `Rc<RefCell<Vec<T>>>` |
| `map[K]V` | wrapped `BTreeMap<K, V>` |
| `interface{}` / `any` | wrapped `Box<dyn Any>` |
| `chan T` | `GoChannel<T>` / sender-receiver helper |

See [docs/rules/wrappers.md](docs/rules/wrappers.md) for wrapper/raw boundary rules.

## Codebase Map

- `go/` contains the old translator.
- `go/expr.go` handles expression generation; `go/stmt.go` handles statement generation.
- `go/typeinfo.go` owns type analysis helpers.
- `go/context.go` and related files manage package/module state.
- `go/stdlib_boundary.go` decides each stdlib package's tier: source, source with hooks, or native. It is the single source of truth for the stdlib boundary.
- `go/stdlib.go` and `go/imports.go` map Go stdlib calls (e.g., `fmt.Println`) to Rust idioms at the call site. This is **not** a Rust port of Go stdlib packages — for stdlib whose Go source the self-transpiled binary needs at runtime, transpile that source instead (see Self-Hosting).
- `go/external_type_stubs.go` generates Rust stubs for external stdlib types referenced through the type system. Existing entries (`token.Pos`, `ast.*`, the temporary `go/types` bridge) are scaffolding, not the project's strategy.
- `tests/<name>/main.go` fixtures are executable behavior specs.
- `tests/<name>/main.rs` and `tests/<name>/Cargo.toml` are generated snapshots and should be committed when the translator intentionally changes them.
- The Rust crates under `tests/<name>/vendor/` are generated too, but they are not committed: `.gitignore` leaves them out. Every run rebuilds them from scratch and they differ by platform. Do not add them back.
- CI regenerates every snapshot and fails when the result differs from what is committed, also when a fixture fails. Run `./test.sh` and commit what it changes before you open a pull request.
- `tests/XFAIL/<name>` contains planned features. Do not manually promote XFAIL tests; `./test.sh` moves them when they pass.
- `tests.bats` is generated by `./test.sh`.

## Type Info Is Authoritative

Every code-generation decision must come from `go/types`. If `GetTypeInfo()` returns nil, or `typeInfo.GetType(node)` returns nil for a node you are about to emit, treat that as a loader/type-checking bug.

When type information is missing:

1. Trace the package-loading path and fix the source of missing type data.
2. Propagate or report `types.Config.Check` and `NewTypeInfo*` errors; do not discard them.
3. If the gap cannot be closed, emit a loud `unimplemented!("type info required for <operation>")` path.
4. Do not add `syntaxFallback`, name-pattern heuristics, or AST-shape inference.

Syntax registries such as `structDefs` may refine emission only after `go/types` has already identified the operation and type boundary.

### Anti-patterns

Concrete patterns that look reasonable but build a shadow type system that is "almost-but-not-quite correct" — the worst kind of bug, because tests under full type info keep passing while self-host and partial-info paths silently emit wrong code. If a code-gen branch matches any of these, fix the type-info source instead.

```go
// CORRECT: route every decision through go/types
typeInfo := GetTypeInfo()
if typeInfo == nil {
    out.WriteString("unimplemented!(\"type info required to lower X\")")
    return
}
if typeInfo.IsMap(expr) {
    // map-specific logic
}

// WRONG: name-pattern guessing
if strings.Contains(varName, "map") { ... }

// WRONG: AST-shape syntax fallback
if typeInfo == nil {
    if _, ok := someAST.Type.(*ast.MapType); ok {
        // pretend we know it's a map
    }
}

// WRONG: swallowing types.Config.Check errors
pkg, _ := config.Check("", fset, files, info)  // never do this
```

## Test Workflow

Never run fixture files directly. Always use `./test.sh`:

- Wrong: `go run ./go tests/foo/main.go`
- Wrong: `cd tests/foo && cargo build && cargo run`
- Right: `./test.sh foo`

The test script transpiles Go, generates `Cargo.toml`, builds and runs the Rust output, compares expected behavior, and updates `tests.bats`.

For a feature or bug fix:

1. Add the focused failing fixture or Go unit test.
2. Implement the translator change.
3. Run `./test.sh <fixture>` or the focused Go unit test.
4. Let passing XFAIL fixtures auto-promote through `./test.sh`.
5. Run the broader suite appropriate to the blast radius before finishing.

Runtime guidance:

- Run only one `./test.sh` process at a time; it rewrites generated Bats files.
- Prefer the default parallel fixture mode when the machine has memory headroom.
- `./test.sh` caps nested Cargo work by default; fixture parallelism is the main concurrency knob. Use `./test.sh --low-memory ...` for memory pressure; it forces one fixture at a time. Use `./test.sh -n 1 ...` only when you specifically need sequential fixture output.
- Treat `Passing: 0/0` as an invalid run, not success.
- For focused Go unit tests, prefer `./go_test.sh -run ...`; it wraps `go test ./go` with a disposable `GOCACHE`.
- For expensive Rust validation, set `CARGO_TARGET_DIR` to a temp directory.

## Self-Hosting

Self-transpiling Go2Rust is the active focus. Self-host failures are translator bugs — they share the same critical path as every other fixture failure.

### Gates

Self-transpiling is not the first validation step. Start with a focused fixture or Go unit test, then `go test ./go`, then the relevant fixture suite.

- Use copied temp workspaces for self-transpile checks. Remove them afterward unless the user explicitly asks to inspect one.
- `KEEP_SELF_TRANSPILE=1` is for short-lived inspection only.
- `self_transpile_check.sh` defaults Cargo to a low-memory profile: single-job Cargo, no incremental, no debug info unless overridden.
- Focused compile check: `./self_transpile_check.sh --cargo-check --package <crate>`
- Broad compile check: `./self_transpile_check.sh --cargo-check`
- Behavior gate: `GO2RUST_BEHAVIOR_TIMEOUT=60s ./self_transpile_check.sh --behavior-suite`
- Focused behavior gate: add `GO2RUST_BEHAVIOR_TESTS="fixture_one fixture_two"` to run a small generated-binary behavior slice while debugging. Set `GO2RUST_BEHAVIOR_JOBS=N` only when overriding `test.sh`'s memory-aware job detection.
- The behavior gate builds the generated Rust transpiler and runs `./test.sh` against that generated binary inside a copied test workspace.
- The copied behavior suite strips committed `.rs`, `Cargo.toml`, and `Cargo.lock` snapshots before running so the generated binary must recreate outputs.
- Generated Rust compiling is not enough. Self-hosting requires behavior equivalence.
- `self_transpile_check.sh` marks its temp workspace with an owner pid and removes stale marked workspaces on startup. Use `GO2RUST_SELF_CLEAN_STALE=0` only when deliberately preserving an old workspace for inspection.
- The self-host script defaults `GOFLAGS` to `-tags=purego` so source-transpiled stdlib packages avoid architecture-specific declarations without Go bodies. Override `GOFLAGS` only when that is the point of the test.

### Strategy: Transpile stdlib, don't bridge it

`go/types`, `go/ast`, `go/parser`, and any other Go stdlib package the self-transpiled binary depends on are *Go source*. Go2Rust's job is to translate Go to Rust. Hand-writing a Rust shim of stdlib behavior is an anti-pattern: it commits the project to maintaining a Rust port of Go stdlib in parallel with the transpiler that exists to produce exactly that.

#### Scope: the source tier

These rules govern **source-tier** stdlib packages and the ordinary-Go part of source+hooks packages. A package's tier is not a per-session judgment. `stdlibBoundaryTier` in `go/stdlib_boundary.go` decides it from mechanical signals (assembly files, functions declared without a body, cgo) plus a short reviewed policy table. [docs/stdlib_boundary.md](docs/stdlib_boundary.md) explains the rule.

- **Native-tier packages are not bridge debt.** `runtime`, `unsafe`, `sync`, `sync/atomic`, `syscall`, `reflect`, and the runtime-bound `internal/*` packages such as `internal/poll` keep their behavior in assembly, compiler intrinsics, or the Go runtime, not in Go source. Hand-written Rust is their permanent implementation. Do not vendor or source-transpile them, and do not add them to a fixture's `source_stdlib_packages`; `TestStdlibBoundaryFixtureRatchet` fails if you do.
- **Stop at the boundary.** When source-stdlib work reaches a native-tier package, directly or through `+deps` expansion, do not follow it down. Burning compile errors inside `internal/cpu`, `internal/abi`, `internal/sync`, or `runtime` is not progress toward self-hosting.
- **Native-tier code still obeys rule 5.** It implements real semantics and panics loudly on anything unsupported. A soft default is as forbidden there as in a bridge.
- **The native tier is not an escape hatch.** A package is native only when `stdlibBoundaryTier` says so. Adding a source-tier package to the policy table to avoid transpiling it is the bridge anti-pattern under a new name. A policy change needs the signals to back it and a reason recorded in the entry.

#### Hard rules

1. **Default action when self-host hits a gap in a source-tier stdlib package: transpile, not bridge.** Vendor the Go source (or the relevant subset) and run it through `go2rust` like any other Go package. The gap that prevents transpilation is the bug to fix — it gets a focused fixture under `tests/XFAIL/<name>/` per Operating Rules.
2. **Bridge debt is defined by behavior, not by file path, marker text, or name.** Bridge debt is any hand-written implementation of source-tier Go stdlib or external-package semantics that substitutes for transpiling that package's Go source. Native-tier packages are outside this definition (see "Scope: the source tier"). It still counts when it is written as a "handler", "typed call-site lowering", "stub emitter", "adapter", "compat helper", "intrinsic", "MACHINERY", generated Rust string, runtime helper, host-side helper process, source-mapped-to-stub conversion, or generated test/vendor snapshot. Moving code out of `go/external_type_stubs.go`, omitting `// TEMPORARY:`, or routing through `go/stdlib.go`, `go/imports.go`, `go/transpile.go`, `go/package_loader.go`, fixture `.go2rust.toml`, or generated `vendor/` output does not make it non-bridge work. The existing user-program stdlib mapping layer is legacy support for non-source-mapped calls; it is not a precedent for self-hosting source-stdlib work. Any new or widened mapping added because a source-transpiled stdlib package cannot compile or run is bridge debt.
3. **Bridge growth is a regression — and so is bridge stasis with no shim moving toward retirement.** Adding lines, adding or widening a bridge debt site anywhere, adding a new `// TEMPORARY:` shim, adding a source-mapped stdlib call-handler exception, or extending an existing bridge without retiring another is a regression that must be justified in the commit message — naming the milestone it unblocks and the planned removal trigger. But "held the bridge flat" is *not* progress and does not satisfy this rule. A flat shim count with no package being driven toward compiling is the loophole that lets the `go/types` core — the actual self-hosting blocker — sit untouched indefinitely. The bar each session is forward motion on the **active target package** (rule 7), measured as a strictly lower transpiled-source error count than the last commit that touched it, or a shim retired outright. No-regression is the floor; it is not the goal.
4. **Every bridge debt site MUST have a registry row in [`docs/bridge_debt.md`](docs/bridge_debt.md), regardless of location.** The row names the Go stdlib symbol or external-package surface being faked, the exact file/function that implements it, the transpiler gap that blocks the real fix, and a fixture path under `tests/XFAIL/` or `tests/` that demonstrates the gap. The current Go test `TestBridgeDebtRegistryCoversAllShims` covers only the historical `// TEMPORARY:` comments in `go/external_type_stubs.go`; passing that test is not proof that no new bridge debt was added elsewhere. Non-`external_type_stubs.go` bridge debt still needs a row before the code change.
5. **Bridge debt MUST panic loudly on every unsupported code path.** No `Default::default()`, no `types_Type::default()`, no `String::new()` returns to fill in for missing behavior, no helper that synthesizes an empty value for a method whose Go counterpart has real semantics. A bridge that returns plausible-but-wrong values is structurally the same bug as the 2026 fallback incident, one layer deeper.
6. **A bridge debt site is removable in one commit once the transpiler can produce the same output.** If a shim, handler, adapter, or helper can't be deleted without a multi-commit refactor, it has grown past scaffold and the next session must shrink it.
7. **One stdlib package is the active target at a time, opted into the pipeline, until it compiles clean and its bridge debt retires.** The bridge-debt registry ([`docs/bridge_debt.md`](docs/bridge_debt.md)) is the authoritative list of still-shimmed packages and bridge-like workarounds; `path/filepath` already proved the pipeline end-to-end (`tests/source_stdlib_path_filepath_isabs/`). Pick the lowest-difficulty shimmed package, add its `source_stdlib_packages` opt-in fixture under `tests/XFAIL/`, and drive its `--cargo-check` error count to zero — each session strictly lower than the last, with both the old and new counts in the commit message (git history is the ledger; do **not** record running counts in this doc). At zero, `./test.sh` auto-promotes the fixture and the matching bridge debt plus its registry row retire in the same commit. Only then advance to the next package. `go/types` is the terminal, hardest target; every other package is a step toward making it transpilable. Creating and burning down these fixtures is the required cadence, not an aspiration.
8. **A package that is genuinely not transpilable yet is a committed decision, not a silent stall.** If the active target cannot be driven to zero this session — a transpiler gap needs a multi-session architecture change — the honest outcome is a commit that (a) captures the specific blocking gap as its own `tests/XFAIL/` fixture and (b) leaves the bridge panicking loudly per rule 5. A documented, loud, panic-on-gap bridge is acceptable indefinitely; a quiet plausible-but-wrong one never is. Reverting toward soft-default bridging to manufacture apparent progress is the 2026 fallback incident again, one layer deeper.

#### Checklist before adding bridge-like code anywhere

Before adding or extending stdlib/external-package semantics by hand in any file, walk this checklist in order. This applies to `go/external_type_stubs.go`, `go/stdlib.go`, `go/imports.go`, translator call-site special cases, source-mapped package adapters, generated Rust snippets, helper processes, test/vendor snapshots, and any renamed equivalent. If any step would take less than the bridge edit, do that step instead.

1. **Can I delete dead surface instead?** Survey existing bridge debt for code no callers actually emit. Deletion is the cheapest progress.
2. **Can I transpile the Go source the bridge is faking?** Vendor it under `tests/XFAIL/<name>/` with `source_stdlib_packages = "..."` and run `go2rust` on it. The compile errors are the punch list.
3. **Can I fix the translator gap directly?** If the source package fails on wrapped-type arithmetic, generics, interface dispatch, constants, pointer identity, or package loading, add the smallest fixture for that language boundary and fix the translator instead of adding stdlib-specific semantics.
4. **Is there existing bridge debt doing this job?** If so, shrink or retire it. Extending it still counts as bridge growth and requires updating its registry row.
5. **Am I using naming to dodge the rule?** If the change would be forbidden when called a shim, it is still forbidden when called a handler, emitter, lowering, adapter, intrinsic, bridge helper, MACHINERY, or source-mapped compatibility path.
6. **Am I about to silently default a value?** If yes, stop. The bridge must `panic!("<bridge> bridge: unsupported <case>; transpile <go pkg> instead — see AGENTS.md")` with a message that points at the registry row.
7. **Did I add or update the registry row before the code?** If not, stop. `go test ./go -run TestBridgeDebtRegistryCoversAllShims` is only a partial guard; review will treat unregistered bridge-like code anywhere as a rule violation even if that test passes.

The first three steps must be tried genuinely. "I considered transpiling but it's hard" without a concrete blocker (file path, error message, fixture name) is not a justification — it's the same energy that produced the bridge in the first place.

#### Why not bridge?

- Drift between native `go/types` and the bridge is its own bug class. Tracking Go releases becomes manual.
- Bridges that return soft defaults silently synthesize type facts — exactly what "Type Info Is Authoritative" forbids.
- The bridge approach scales linearly with stdlib surface area; the transpile approach scales with transpiler completeness, which the project needs anyway to claim self-hosting for non-trivial Go.
- Every hour spent on the bridge is an hour not spent making the transpiler complete enough to handle real Go.
- The bridge once grew ~860 lines with new `// TEMPORARY:` scaffolds and zero removals over a two-week stretch — the May 2026 trigger for these rules. That trajectory, *and* the "held flat, never shrank" stall that tends to follow it, is the "drifting into a Rust port of Go stdlib" pattern these rules exist to stop.

#### Infrastructure for transpile-instead

The pipeline exists and is opt-in per import path:

- `--source-stdlib-packages=path/filepath,go/token` on the `go2rust` CLI
  (or `GO2RUST_SOURCE_STDLIB_PACKAGES` env var) tells the loader to fetch
  the named stdlib package's Go source via `packages.Load` and run it
  through the normal transpilation path instead of registering a bridge
  stub. Supports `all`, `std`, and `<prefix>/...` patterns.
- Fixtures opt-in via `.go2rust.toml` with a `source_stdlib_packages = "..."` line; `tests.bats` reads it and passes the flag.
- The loader (`go/package_loader.go` — `shouldTranspileStdlibPackage`, `collectAllPackages`) and the transpile context (`isSourceMappedPackagePath` in `go/context.go`) keep bridge stub registration off for opted-in packages and generate a `vendor/<rust_crate>/lib.rs` instead.
- The first package through this pipeline is `path/filepath`: `tests/source_stdlib_path_filepath_isabs/` transpiles it from source and **passes**. It is the proof the pipeline produces compiling, behavior-correct Rust from real stdlib source — and the template for every remaining package on the punch list.

**The remaining blocker is not infrastructure; it is transpiler completeness.** `path/filepath` now transpiles and runs; the rest of the punch list still produces Rust that does not compile. Illustrative `--cargo-check` error counts on the system Go 1.24 stdlib (re-run the pipeline for current numbers — these are not a checkpoint):

- `errors` — ~38 errors
- `path` — ~11 errors
- `go/token` — ~19 errors

These are real transpiler gaps (wrapped-type arithmetic, generics handling, type inference on wrapped values, missing trait derives on wrapped types) that surface on stdlib shape and don't show up in the narrower fixture corpus. Each is a focused fixture target under `tests/XFAIL/` per rule 7.

**So the work is not "build pipeline" (built) and not "hold the bridge flat" (a stall) — it is "drive the active target package to zero `--cargo-check` errors so its bridge debt retires," per rule 7. Each closed gap moves a package closer to compiling clean; each compiled package drops bridge debt and its registry row (`./test.sh` auto-promotes XFAIL → passing). Progress is measured in bridge debt retired and target-package errors burned down, never in the bridge line count holding steady.**

### Triage Principles

**The 2026 fallback incident.** Between commits `470fcb0b..3e3d9fc3` (May 2026) 15 distinct syntax-fallback branches were added across `captures.go`, `expr.go`, `stmt.go`, `slice_elem_ptr.go`, `typeinfo.go`, and others. The root causes were upstream type-info gaps: local fallback packages lacked a project-aware `types.Importer`, type-check errors were silently dropped, and self-generated `go/types` stdlib stubs returned default success instead of doing real type checking. The fallbacks then produced many wrong code paths instead of forcing those boundaries to be fixed. **One type-info source fix beats N heuristic patches every time.** Any new branch that starts with `if typeInfo == nil { /* guess */ }` or "if `structDefs` has this name" should be treated as a regression toward that incident.

- Use self-hosting errors as translator feedback. Reduce generated Rust compile errors or behavior mismatches to focused fixtures before patching broadly.
- Generated stdlib stubs must not silently synthesize `go/types` facts. If self-hosting reaches `types.Config.Check` or `types.NewChecker(...).Files`, transpile the relevant `go/types` source (see "Strategy: Transpile stdlib, don't bridge it") or panic loudly at that boundary. Do not hand-write a Rust shim that returns plausible-but-empty `types.Type` values.
- Do not patch callers with AST-shape type guesses to compensate for missing type information.
- If `rustc` is killed on a generated dependency crate, inspect generated Rust shape before assuming a semantic type error. Large single expressions can kill the compiler even when semantics are otherwise right.

### Source-Preserving Fixes

- Do not fix a self-hosting blocker by broadly folding source constructs into constants.
- Preserve user constants and expressions such as `First`, `"(".len()`, or named integer expressions unless a go/types-proven stdlib selector has no usable generated Rust value.
- When a generator helper changes many unrelated `tests/*/main.rs` snapshots, stop and narrow the helper before committing. Broad snapshot churn usually means the translator started optimizing instead of translating.
- If a behavior-suite failure exposes a broad helper issue, add the smallest fixture that captures the translator boundary and use that fixture to drive the fix.

### Process Hygiene

- Do not store dated "current checkpoint" status here. Git history and current command output are authoritative.
- If a self-transpile check gets past prior Rust errors and exposes later errors, that is progress. Record old and new error sets in the issue, commit message, or working notes tied to the change, not as a stale root-doc checkpoint.
- Before starting a full suite or self-transpile check, inspect whether another `./test.sh`, Bats, Cargo, rustc, or Codex-owned validation run is already active.
- Do not stack single-job self-transpile on top of a parallel fixture run unless explicitly asked for maximum throughput.
- If fixture tests feel slow, verify the startup line or process state before changing commands. Fixture runs should say `Running tests in parallel with N jobs`.
- If `./test.sh` reports `Passing: 0/0`, inspect the filter, dependencies such as GNU parallel, and raw script output.
- When the machine feels slow or disk usage looks wrong, measure cache/log/workspace sizes before guessing. In this repo, start with `./cleanup.sh --pressure --keep-repo-artifacts`; with no arguments, `./cleanup.sh` prints the same diagnostic report and does not remove anything.
- A build cache is safe to clear without asking anyone, whoever filled it: `go clean -cache` for `~/.cache/go-build`, and old Cargo targets. Caches rebuild themselves. On Nov 25 a 27 GB Go cache filled the cloud disk, and the chat stopped to wait for Tyler's yes: "I don't see why you or I should even be involved... I can clear its cache all at once."

### Collaborating With the Continuous Loop

- **Track new work in GitHub issues.** Linear's free plan is out of issues, so new bugs and follow-ups are GitHub issues (`gh api repos/tylerlaprade/go2rust/issues`). Existing Linear issues (DEV-…) stay in Linear. Before starting something, check open PRs and both trackers, and claim an issue with a comment.

A continuous Codex loop may be committing to `master` in parallel with your session. Treat the working tree and `HEAD` as moving under you. These lessons were paid for in thrash; follow them.

- **`HEAD` moves constantly. Re-check it.** The loop commits every few minutes. After any pause, re-read `git log --oneline` before reasoning about state, staging, or amending. An error-count "baseline" from earlier in your session is already stale.
- **Do not edit a file or codegen path the loop is actively changing.** The tells: an `Edit` fails with "file modified since read," or you re-read a function and it has been rewritten between your read and edit. Editing into that hot zone produces thrash and intermingled WIP that you cannot cleanly separate. Step out and pick a non-colliding target, or capture the work as a fixture (below) and let the loop finish.
- **Implement to the COMMITTED `HEAD` contract, not the working-tree target.** While mid-implementation the loop may flip-flop an in-progress decision several times in minutes (this session: a test's expected interface representation flipped bare↔wrapped↔local-vs-imported across three of my reads). Chasing the working tree wastes effort. Read what committed `HEAD` asserts and build to that; if `HEAD` is internally inconsistent (function vs its own test), that is the bug to reconcile.
- **Division of labor converges naturally — capture the spec, let the other side implement.** Repeatedly this session the loop and a Claude session arrived at the same fix from opposite ends: one wrote the failing fixture or unit test (the spec), the other wrote the implementation. When you discover the loop is mid-implementation of a bug you were about to fix, commit the minimal failing fixture under `tests/XFAIL/` instead and let the loop's fix auto-promote it. Examples: `resolver` implementing `ast.Visitor`, source-stdlib imported-interface impls, interface-slice composite-literal element boxing.
- **Selectively stage only your hunks.** `git add <your files>`; the `hk` pre-commit hook stashes unstaged loop WIP, runs gofmt + `go vet` on the index, commits, then restores. If your change is intermingled with loop WIP in one file, extract just your hunk (`git apply --cached <hunk-patch>`) — never `git commit <path>`, which sweeps the whole working-tree file including the loop's uncommitted work.
- **Attribute error-count deltas with a clean before/after, not a raw one.** Because the loop moves `HEAD` mid-measurement, measure your change's real impact by stashing only your file, building `HEAD`, measuring, then restoring (`git stash push -- <file>` … build … `git stash pop`). A naive before/after spanning the loop's commits misattributes its work to yours and vice versa.
- **Chain the stash with `&&`, or copy the file aside instead.** Every worktree of a clone shares one stash list. If `git stash push` fails (a pathspec typed from a subdirectory, say), a following `git stash pop` applies whatever stash is on top, someone else's included. `cp file /tmp/x && git show HEAD:path > file` … `cp /tmp/x file` cannot pick up another stash.
- **Never commit a state that depends on the loop's uncommitted WIP.** If `./test.sh` promotes your XFAIL because the loop's uncommitted fix makes it pass, do not commit that promotion — at `HEAD` (without the loop's WIP) the fixture is red. Restore your committed location and let the loop commit its fix and promote together.

## Detailed Rules

- [docs/orchestration.md](docs/orchestration.md): self-host orchestration philosophy — ground-truth checks before trusting history, the verification cost ladder, probe fixtures for cheap partial self-host checks, the one-compile-at-a-time resource budget, and the parallel-draft / serial-apply / verify-once engine.
- [docs/stdlib_boundary.md](docs/stdlib_boundary.md): which stdlib packages are transpiled from source and which are hand-written Rust, how a package's tier is decided, and the rules for native code and hooks.
- [docs/rules/wrappers.md](docs/rules/wrappers.md): wrapped vs raw values, maps, slices, pointers, constants, ranges, interfaces, errors, and package globals.
- [docs/rules/call-arguments.md](docs/rules/call-arguments.md): function/method argument wrapping, function values, variadics, external stubs, receivers, and nil.
- [docs/rules/closure-capture.md](docs/rules/closure-capture.md): capture analysis, defer state, function literals, range captures, and closure-specific map access.
- [docs/rules/sync.md](docs/rules/sync.md): `sync.Mutex`, `sync.Once`, assignment evaluation order, switch/loop control flow, and lock lifetime rules.

See `README.md` and `ROADMAP.md` for current feature support, limitations, and planned optimizations.
