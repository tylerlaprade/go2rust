# The Stdlib Boundary

Go2Rust provides the Go standard library to generated Rust in two ways.

- **Translated.** The package is Go, and the translator translates it from
  its source like any user package. Never hand-write Rust for it.
- **Native.** The package is bound to the Go runtime. `rt/src/native/`
  provides it in hand-written Rust, and it is never translated.

A translated package can have **hooks**: functions that Go declares without
a body, because the runtime, the compiler or an assembly file supplies them.
The package is translated and `rt/src/native/` implements those functions.

`rules.NativePackage` lists the native packages, and every other package is
translated. The hooks need no list. `tools/rules_std.sh` type-checks every
package a program can import, on all six targets, and fails when a function
without a body has no version in `rt/src/native/`.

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
- The package reads the runtime's own memory layout. The runtime's
  descriptors carry gc's abi data and its values are laid out as gc's
  (docs/reflect_from_source.md), so `internal/abi`, `internal/reflectlite`,
  `reflect` and `internal/runtime/maps`, which read them, are translated
  from source over the runtime's hooks.

Translating a function without a body yields a declaration with nothing
behind it. Almost no ordinary Go program touches this layer directly, so
handling it by hand does not weaken the transpiler's claim to translate Go.
Other Go-to-X compilers draw the same line: GopherJS overlays hand-written
"natives" on the upstream library, and TinyGo ships its own `runtime`,
`reflect`, and `sync`.

The opposite mistake is just as real. `go/types`, `go/parser`, `go/ast`,
`strconv`, `fmt` and most of the library are ordinary Go. A hand-written Rust
stand-in for one of those is a fake, and a fake `go/types` that returned
success without type-checking is what invalidated the May 2026 self-host
numbers.

The translator builds the library with the tags `purego` and
`math_big_pure_go`, which choose the Go versions of functions that also have
assembly.

## Judgment calls

- **`os` and `net` are translated.** They sit on `syscall` and
  `internal/poll`, and most of their files are for one platform, but that is
  how Go selects source for a target. It does not mean the code calls the
  system: `os.IsPathSeparator` lives in `path_unix.go` and is one comparison.
- **`runtime/debug` and `runtime/metrics` are translated.** Their paths start
  with `runtime/`, and they are mostly ordinary Go: build-info parsing, stack
  formatting, metric descriptions.
- **`sync` is translated.** So is `internal/sync`, whose hash trie Go's
  `sync.Map` uses. The runtime supplies the semaphores, notification lists,
  spinning, clock, randomness and fatal errors. A pool pins a processor while
  using its local queue. The collector signals when a collection ends, and
  the monitor or the next pool operation runs Go's registered cleanup under
  the same pin. `sync/atomic` is native.

## Rules for native code

1. **Real semantics.** Implement what the Go package does. Do not return a
   default to make a caller compile.
2. **Panic on anything unsupported.** An unimplemented function or case calls
   `panic!` with the Go symbol name. A plausible wrong value is never
   acceptable.
3. **Behavior fixtures.** Each native function that generated code can reach
   is exercised by a fixture that compiles, runs, and matches Go's output.
4. **Stay below the boundary.** Native code implements native packages and
   hooks. It never implements a function that has a Go body the translator
   can translate.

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
  the translated function.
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

Run `tools/rules_std.sh`. It fails when a package declares a function without
a body that `rt/src/native/` does not have. Read the new declaration and add
the hook.
