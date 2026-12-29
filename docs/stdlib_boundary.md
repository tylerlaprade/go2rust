# The Stdlib Boundary

Go2Rust provides the Go standard library to generated Rust in two ways. Which
way applies to a package is decided here, once, and not case by case.

- **Source tier.** The package is ordinary Go. Transpile it from source like
  any user package. Never hand-write Rust for it.
- **Native tier.** The package is bound to the Go runtime, the compiler, or
  the operating system. Provide it in hand-written Rust. Never
  source-transpile it.

A third, small group sits between them:

- **Source with hooks.** The package is ordinary Go except for a few named
  functions that are declared without a body. Transpile the package from
  source and resolve only those functions by hand.

For `cmd/go2rust`, [`rules.NativePackage`](../rules/decl.go) lists the native
packages. Every other package is translated from its Go source, with its hooks
resolved as described below.

For example, `cmd/go2rust` translates `sync` and `internal/sync` from
source. Go's `sync.Map` uses the hash trie in `internal/sync`. The runtime
supplies the semaphores, notification lists, spinning, clock, randomness
and fatal errors. A pool pins a processor while using its local queue.
The collector signals when a collection ends, and the monitor or the next
pool operation runs Go's registered cleanup under the same pin.
`sync/atomic` supplies native atomic operations.

The old translator in `go/` uses `stdlibBoundaryTier` in
[`go/stdlib_boundary.go`](../go/stdlib_boundary.go). The ordered rules, example
counts, judgment calls, fixture baseline and upgrade check below describe that
classifier.

## Why the boundary exists

The bottom layer of the standard library is not ordinary Go. Its behavior is
not in the Go source:

- Assembly files hold the function bodies (`internal/bytealg`,
  `sync/atomic`, `internal/cpu`).
- The compiler replaces calls with intrinsics (`unsafe`, `sync/atomic`,
  `internal/runtime/atomic`).
- A function is declared without a body and the runtime supplies it at link
  time through `//go:linkname` (`sync.runtime_Semacquire`, `time.now`,
  `os.runtime_args`).
- The package reads the runtime's own memory layout (the scheduler's
  packages under `internal/runtime/`). The runtime's descriptors carry gc's
  abi data and its values are laid out as gc's (docs/reflect_from_source.md),
  so `internal/abi`, `internal/reflectlite`, `reflect` and
  `internal/runtime/maps`, which read them, are translated from source over
  the runtime's hooks.

Transpiling such a package "from source" yields declarations with nothing
behind them. Almost no ordinary Go program touches this layer directly, so
handling it by hand does not weaken the transpiler's claim to translate Go.
Other Go-to-X compilers draw the same line: GopherJS overlays hand-written
"natives" on the upstream library, and TinyGo ships its own `runtime`,
`reflect`, and `sync`.

The opposite mistake is just as real. `go/types`, `go/parser`, `go/ast`,
`strconv`, `fmt` and most of the library are ordinary Go. A hand-written Rust
stand-in for one of those is a fake, and a fake `go/types` that returned
success without type-checking is what invalidated the May 2026 self-host
numbers. The source tier stays under the "transpile, don't bridge" rules in
`AGENTS.md` with no exceptions.

## How a package gets its tier

For the old translator in `go/`, the rules apply in this order. The first one
that matches decides.

1. `runtime`, `runtime/internal/...`, `internal/runtime/...` and `unsafe` are
   native. The public packages under `runtime/` are not covered by this rule.
   Each has its own entry, because some of them are ordinary Go:
   `runtime/debug.ParseBuildInfo` is a parser like any other.
2. A package with an entry in `stdlibBoundaryPolicy` gets the entry's tier.
   A native entry holds whatever the signals say, so `sync` is native even on
   a build where it shows none. A source+hooks entry is checked against the
   signals: every bodyless function must be in its hook list, and assembly
   or cgo is allowed only if the entry says the package has it. If the build
   leaves no signals at all, the package is plain source.
3. A package with no signals is **source**. The signals are mechanical, read
   for the current build configuration: assembly files, functions declared
   without a body, and cgo.
4. Signals in an `internal/` or `vendor/` package: **native** by default.
5. Signals in a public package with no policy entry: classification returns an
   error. The package needs a reviewed decision.

The policy table holds the decisions that signals cannot make alone. Each
entry carries a reason. A source+hooks entry lists, by exact name, the
functions that may lack a body. A function outside that list is an error, and
a bodyless method is recorded as `Recv.Name` so it cannot pass as a function
of the same name.

Signals are read with `-tags=purego`, the self-host default. Hook lists cover
amd64 and arm64. Another architecture can declare accelerators under other
names, and the closure test will ask for a decision when it does.

## What this looks like for go2rust itself

go2rust's own dependency closure under Go 1.27 with `-tags=purego` on Linux is
156 standard-library packages:

| Tier | Packages | Examples |
| --- | --- | --- |
| source | 114 | `strconv`, `fmt`, `go/ast`, `go/parser`, `go/token`, `path/filepath` |
| source with hooks | 14 | `go/types`, `time`, `os`, `math`, `math/big`, `math/rand`, `iter`, `internal/abi`, `internal/reflectlite`, `reflect` |
| native | 28 | `runtime`, `unsafe`, `sync`, `sync/atomic`, `syscall`, `internal/poll`, `internal/bytealg`, `internal/cpu` |

`go/types` is in the hooks tier only because it declares one linkname symbol
for outside callers. Nothing in the package calls it. For transpilation it is
ordinary Go.

These counts are an illustration. For current numbers on your toolchain, run:

```sh
./go_test.sh -run TestStdlibBoundaryCoversSelfHostClosure -v
```

Two environment variables widen the check:

- `GO2RUST_STDLIB_BOUNDARY_SCOPE=std` classifies the whole standard library.
- `GO2RUST_STDLIB_BOUNDARY_TARGET=darwin/arm64` classifies for another
  platform.

The policy has been checked against Go 1.24, 1.25, 1.26 and 1.27 on
linux/amd64, linux/arm64, darwin/arm64, darwin/amd64 and windows/amd64.

## Judgment calls

Signals do not settle these. They are decisions, and they can be revisited in
one place.

- **`os` is source with hooks.** An earlier version of this document made it
  native, on the grounds that it sits on `syscall` and `internal/poll` and
  most of its files are per-platform. That was the wrong test. A per-platform
  file is how Go selects source for a target; it does not mean the code calls
  the system. `os.IsPathSeparator` lives in `path_unix.go` and is one
  comparison. Calling all of `os` native would have licensed a hand-written
  copy of every such function.

  What `os` gets from outside Go is nine functions without a body: the
  arguments, the exit hook, a random seed, and a few libc and pidfd calls. The
  boundary is below it, at `syscall` and `internal/poll`, which are native.

  Open question, for the design of the native tier: the Go bodies of
  `os.Open` or `(*File).Read` are correct, but they need a hand-written
  `internal/poll` and `syscall` with Go's exact shapes underneath. It may be
  far less work to provide some `os` operations directly on Rust's `std::fs`.
  If so, each one is listed by name as a reviewed replacement, the way hooks
  are listed now. The package does not go back to native as a whole.

  For callers using the external `io/fs` types, the direct `os.Open`
  replacement preserves the observable `*os.PathError` shape (`Op`, `Path`, `Err`, `errors.As`, `errors.Is`, and `errors.Unwrap`).
  The final operating-system error text is intentionally platform-specific;
  parity tests compare the concrete fields and error category rather than a
  Linux-only message. The source-mapped case has a distinct Rust error type
  until the native producer returns the translated `io/fs.PathError`.
  `tests/XFAIL/source_stdlib_os_open_path_error/` covers that boundary.
- **`net` is source with hooks**, for the same reason as `os`.
  `net.JoinHostPort` is a colon search and a string concatenation, and a
  program that never opens a socket can use it. `net` declares three
  functions without a body. Its cgo name resolver is optional: the Go
  resolver is complete. Sockets are ordinary Go on top of `syscall` and
  `internal/poll`. The same open question applies: dialing and listening may
  be better provided on Rust's `std::net` as named replacements.
- **`runtime/debug` and `runtime/metrics` are source with hooks.** The path
  starts with `runtime/`, and the packages are mostly ordinary Go: build-info
  parsing, stack formatting, metric descriptions. The runtime supplies eleven
  functions in the first and one in the second. `runtime/pprof`,
  `runtime/trace`, `runtime/cgo` and the sanitizer packages stay native.
- **The old translator treats `sync` as native.** It provides its own locks,
  wait groups, condition variables, pools and maps.
- **`time` is source with hooks.** The clock and timers come from the runtime
  (seven or eight functions). Formatting, parsing, durations and calendar
  arithmetic are a few thousand lines of ordinary Go that are easy to get
  subtly wrong by hand.
- **`math` and `math/big` are source with hooks.** Their bodyless functions
  are CPU accelerators with complete Go fallbacks. `-tags=math_big_pure_go`
  removes every hook from `math/big`.

## Rules for native-tier code

Native-tier Rust is permanent. It is not bridge debt and it does not need a
row in `docs/bridge_debt.md`. It does have to earn trust:

1. **Real semantics.** Implement what the Go package does. Do not return a
   default to make a caller compile.
2. **Panic on anything unsupported.** An unimplemented function or case calls
   `panic!` with the Go symbol name. A plausible wrong value is never
   acceptable.
3. **Behavior fixtures.** Each native function that generated code can reach
   is exercised by a fixture that compiles, runs, and matches Go's output.
4. **Stay inside the tier.** Native code implements native-tier packages and
   the listed hooks of source+hooks packages. It never implements a
   source-tier symbol.

## Source packages the runtime calls

Go's `runtime` is not the bottom of the import graph. It imports ordinary Go
packages and calls them: a map is `internal/runtime/maps`, Go's swiss map,
which uses `internal/runtime/math`. `cmd/go2rust` translates both from source
like any other package, so neither is in `rules.NativePackage`, and the
hand-written runtime (`rt/`) calls the translated map.

A translated crate depends on the runtime's crate, so the runtime cannot name
it. An **adapter** connects them: a hand-written Rust file under
`rt/adapters/`, at the package's import path (`rt/adapters/internal/runtime/maps.rs`).
The translator compiles the adapter into the package's crate as the module
`runtime_adapter` and calls its `install` first in the package's initializer.
`install` hands the runtime a table of the package's functions
(`gort::map::MapRuntime`). Every program imports the packages that have
adapters, and its `main` package initializes them before its other imports,
as Go initializes `runtime` and what it imports before any other package.

Rules for an adapter:

1. **It converts and forwards.** Each function turns the runtime's raw
   pointers into the translated package's types and calls one translated
   function. It holds no map logic: Go's source is the implementation.
2. **Rust checks it against Go's source.** The adapter names the translated
   functions with their own signatures, so a Go release that changes one
   fails to compile instead of misbehaving.
3. **It states what the runtime assumes about layout.** The runtime keeps a
   `maps.Iter` in fixed storage and allocates a `maps.Map` itself: the
   adapter reports their sizes and asserts their alignment.

## Rules for hooks

A hook is one bodyless function in an otherwise ordinary package. Resolve each
one in one of three ways, and say which in the code:

- **Runtime-supplied** (`time.now`, `math/rand.runtime_rand`): implement it in
  native Rust.
- **Implemented in another Go package** through `//go:linkname`
  (`mime/multipart.readMIMEHeader` lives in `net/textproto`): route the call to
  the transpiled function.
- **Declaration only** (`go/types.badlinkname_Checker_infer`): nothing calls
  it. Emit nothing.

The network poller is internal/poll's runtime-supplied hooks
(`runtime_pollOpen`, `runtime_pollWait`, `runtime_pollSetDeadline`, ...,
in `rt/src/native/internal_poll.rs`). On Unix, a goroutine that waits for a
descriptor blocks the worker thread it runs on in poll(2) on it, with the
deadline as the timeout, and on a pipe that closing the
descriptor or moving the deadline writes to. As with gc's poller, a regular
file or a directory is refused (EPERM) and stays in blocking mode; sockets,
pipes and terminals are watched, so net, os/exec's pipes and deadlines work
as in Go.

os/signal's hooks (`signal_enable`, `signal_recv`, ..., in
`rt/src/native/os_signal.rs`) are gc's signal queue: a caught signal's
handler marks it pending and wakes `signal_recv` through a pipe, and a
signal's disposition is set with signal(2).

## State of enforcement

The classifier and its tests exist. The loader does not consult the boundary
yet: `isSourceTranspilableStdlibPackage` in `go/package_loader.go` still
excludes only `runtime` and `unsafe`, so a fixture that opts in can still
source-transpile `sync/atomic` or `internal/bytealg`.

Until the loader enforces the boundary, `TestStdlibBoundaryFixtureRatchet`
holds the line. `go/testdata/stdlib_boundary_fixture_baseline.txt` has one line
per offending opt-in in a fixture's `source_stdlib_packages`:

- a token that names one native-tier package, such as `sync/atomic`, or
- a broad token, such as `os+deps` or `os/...`, whose expansion reaches at
  least one native-tier package. The token is recorded as written, because the
  packages it reaches change with the platform and the Go version.

The test expands each token the way the loader does: `+deps` follows
standard-library imports transitively, and the loader's own
`isSourceTranspilableStdlibPackage` filters the result. A wildcard is read as
every package it can match, which is the most the loader could select.

An offending opt-in outside the baseline fails the test. A baseline line that
no longer applies also fails, so the file can only shrink. After removing
native-tier packages from a fixture, prune the baseline with:

```sh
GO2RUST_UPDATE_STDLIB_BOUNDARY_BASELINE=1 ./go_test.sh -run TestStdlibBoundaryFixtureRatchet
```

Pruning only drops lines. It never adds one, so a change that removes one
opt-in and adds another still fails until the new one is gone.

A fixture can also opt into a package outside go2rust's own dependencies. If
that package needs a boundary decision, the ratchet reports it.

## The cache of translated packages

The translator keeps the crate of each package a program imports in its cache (`-cache`), and a standard library package's crate is reused as long as nothing it was made from has changed and nothing in it has been touched since.

Each crate holds one record, `.go2rust-sources`, which says what the crate was written from and what was written:

- one key for each target whose translation is in the crate, in the order they were merged, when every one of them can be reused;
- for every file the translator wrote into it (the Rust, the line tables, `Cargo.toml`), the hash of what the file was made from and the hash of its bytes.

A target's key is a hash of what its translation of the package reads:

- the translator's own executable, so any change to the rules makes every crate anew;
- what `rustfmt --version` prints, or `none`;
- where the runtime is from the crate, and the runtime's adapters;
- the package's Go files for that target by path and content, the keys of the packages it imports, and each function another package implements for it.

The record's keys are written from the translations that went into the crate, never from what a run expected to translate. Before anything is type-checked, a run plans which packages each target will translate (`translator.plan`), from the listing of each target's files and imports, hashing the files from disk. A crate is reused only when the record's keys are exactly the planned targets' keys, in the order of `-targets`, which the merged Rust follows, and every file the record names still has its recorded bytes. Then no target translates it and nothing is written. A crate written from two targets cannot pass for one that four targets translate, and a crate that lost a file, had one edited, or was formatted by another rustfmt is made again.

The targets are then loaded and translated two at a time, each load dropped when its translation ends, so a run never holds more than two targets' type-checked packages. Each load computes its keys again from the bytes it parsed, and those are the keys a crate's record gets. A target that is about to skip a crate found current first compares its own key for the package with the planned one, and the run stops with an error when they differ: a crate is skipped only when what the target loaded is what the record was written from.

A crate is written so that two translators working in one cache cannot vouch for each other's files. The Rust is formatted in a folder of the writer's own, each finished file is put in place by a rename, and the record, with the keys and the hashes of the bytes this writer meant to write, goes in last, by one rename. Files of two writers mixed in one crate then fail the record that is there, and the crate is made again. When rustfmt fails, the record gets no keys and no entry for the files it failed on.

A crate's Rust should not depend on which program asked for it, or programs sharing a cache would keep writing it again. So a standard library package that the program's translation reaches on one target is translated for every target that has the package. Reaching it means what translation means: translation stops at a native package, so a package that a target imports only through a native package is not reached there, and that target gets it as one of the others' packages. `TestSharedCratesDoNotDependOnTheProgram` and `TestASharedCacheHoldsWhatEachProgramAloneWrites` hold that: the second translates two programs into one cache in several orders and compares it, byte for byte, with what each writes alone. `TestTheTranslationPlanIsWhatIsTranslated` holds the plan to the packages each target translates, and its keys to the keys of what each target loads.

Translated every time, whatever the cache holds: the program's own packages, packages outside the standard library, and a package with a `//go:embed` directive, whose crate holds the embedded files (`cmd/go2rust/current.go`).

Tags can change which files of a standard library package are built, so each set of tags from `GOFLAGS` has a cache folder of its own beside the untagged one (`cacheFor`).

A package can import another only to run its init, while the other calls back into it through a linkname: `time` and `time/tzdata` do under `-tags=timetzdata`. Rust crates cannot depend on each other in a circle, so the first drops the import, and each package that imports the first also runs the other's init, after the first's and before its own variables (`cmd/go2rust/linked.go`).

## When Go is upgraded

Run the closure test. It fails with the package and function names when:

- a public package gains assembly, a bodyless function, or cgo and has no
  policy entry, or
- a source+hooks package declares a hook outside its list.

Read the new declaration, decide the tier or add the hook, and record the
reason in `stdlibBoundaryPolicy`.
