# Go2Rust [![Gate](https://github.com/tylerlaprade/go2rust/actions/workflows/gate.yml/badge.svg?branch=master&event=push)](https://github.com/tylerlaprade/go2rust/actions/workflows/gate.yml?query=event%3Apush)

The last Go program you'll ever need!

<p align="center">
  <img alt="gopher2ferris" src="gopher2ferris.png" /></a>
    <i>Artwork by <a href="https://bwh-art.carrd.co/">Bonnie Hansen</a></i>
</p>

A conservative Go-to-Rust transpiler that prioritizes correctness over performance.

Translated programs must build and run on every [supported target](#supported-targets).

## Usage

```bash
# Install the garbage collector that translated programs use
brew install bdw-gc pkgconf              # macOS
sudo apt install libgc-dev pkg-config    # Debian and Ubuntu

# Build the transpiler
go build -o go2rust ./cmd/go2rust

# Transpile the Go package in a folder and everything it uses, and run it
./go2rust ./tests/hello_world /tmp/hello
(cd /tmp/hello && cargo run)
```

On Windows, follow [these steps](#trying-the-translator-on-windows) instead.

Name the folder of a `go.mod` to transpile every package of that module into one Cargo workspace:

```bash
./go2rust ~/my-module /tmp/my-module-in-rust
```

The output needs nothing else from go2rust, so you can move it to another folder or machine and build it there. Your packages keep their Go paths. A program small enough to need only Rust's library has Rust's spelling for its names, such as `user_id` for `userID`; a larger one keeps Go's. `vendor/` holds the packages of other modules, and `vendor/go/` holds the runtime and the parts of Go's library that your packages can reach; what they can't is left out. In `use` lines, a package's name is made from its import path: `github.com/gin-gonic/gin` is `go_github_com__gin__gonic_gin`, and a path that is long or has other punctuation gets the end of the path and a hash.

A small program can use several packages of its own without bringing along Go's runtime or standard library. You get `Cargo.toml`, `src/main.rs` and Rust modules for the other packages. A package may also have a [file of helpers](docs/plain_helpers.md), for example to stop reading at Go's line length limit or to parse a network such as `192.0.2.1/24`. The translator adds `fastrand` for unseeded `math/rand` draws, `getrandom` for `crypto/rand.Int` and [`go_input`](go_input/README.md) for typed input to `Cargo.toml` when the program needs them. It names any Go tests it leaves out. If it can't translate the whole program, it lists the places it couldn't translate and writes nothing. If the translated program crashes, it exits with 101 instead of Go's 2 and prints Rust's message. The Rust keeps close to your Go, so `cargo build` and `cargo clippy` list places you may want to tidy, and `cargo clippy --fix` makes many of those changes for you.

A named slice of boolean rows with one owner can keep its methods in plain Rust. A method that changes a cell borrows the rows with `&mut self`. A reader takes `&self`. When `fmt.Print` calls the slice’s `String` method and go2rust can rule out a panic, Rust calls it through `Display`.

In plain Rust, `s[i]` reads a byte even when a character takes several bytes. A line from a scanner keeps its bytes even if they aren’t valid UTF-8. A program can read all of standard input with `io.ReadAll` if it checks the error before using the bytes.

Programs that print the local time in `log` use `chrono`. On Linux and macOS, the time can differ from Go’s if `TZ` names a missing zone or gives a rule such as `UTC+3`.

A recursive function can run out of stack sooner in Rust, especially on Windows. If the calls never stop, a release build can loop forever where Go would crash.

You can edit your Rust and still get back a part of Go's library that was left out, if you have the Go source:

1. Add a file such as `keep.go` to the Go package whose Rust needs the part, and use it there: `var _ = strings.Fields`.
2. Translate into another folder with the same options and the same versions of go2rust and Go, and copy that folder's `vendor/go` over your own. Your other files stay as they are.
3. If the other folder's `Cargo.toml` for your package lists crates that yours doesn't, such as `go_bufio`, copy the lines that name them too: under `[dependencies]` in `Cargo.toml`, and the `use` lines and calls of `init()` in `main.rs` or `lib.rs`. Put each where the other folder has it; the calls go inside `DONE.call_once(|| { … })`. Before your Rust can use a map in a program that had none, it needs `go_internal_runtime_maps`: `var _ = map[string]int{}` in `keep.go` brings it.

A package whose prints are simple, such as numbers and text, uses the runtime's small printer: `use gort::fmt;`. It stops with a message if your edits give it a value it can't print, such as an error or a type with a `String` method. To print those, get back Go's own `fmt` the same way, with `var _ = fmt.Errorf` in `keep.go`, and change each `use gort::fmt;` in the package to `use go_fmt as fmt;`, keeping one such line in a file.

Keep `keep.go`, and add to it the next time. A translation without it leaves the part out again.

These steps don't work for a small program, which has no `vendor/`. To use Go's library in one, use it in the Go source and translate again.

On Windows, keep the output folder's full path to 80 characters or fewer. Microsoft's linker can't open files whose paths are 260 characters or longer.

You can transpile into the same folder again. If you have changed a file there or added your own, go2rust stops and names it, unless you pass `-force`.

A module's Go tests come along, run by Go's own `testing` package. `cargo test` builds and runs them and prints what `go test` prints:

```bash
cargo test                                      # every package
cargo test -- ./store -run 'TestAdd|TestSum' -v # one package, with go test's flags
```

- Benchmarks (`-bench`) and examples run too. `-fuzz`, `-cover`, `-race` and `-json` work only with `go test` on the Go source, but a fuzz test's seeds run here as they do there.
- When a package's tests can't be translated, go2rust names it, and `cargo test` reports it as failed. The program still builds.
- Of the files beside your Go code, only the `testdata` folders are copied. A test that reads any other file, or runs the `go` command on your source, can fail or skip here, or pass without checking anything. `cargo test` names the files of your module that a package's tests looked for and didn't find.

The output folder can be inside a Go module. go2rust then writes a `go.mod` there, so that Go leaves the folder out of your module.

### The translator (`cmd/go2rust`)

The translator is one local rule per Go
construct ([docs/translation_rules.md](docs/translation_rules.md)), the
whole standard library translated from source above a hand-written runtime
(`rt/`), and every Go type a Rust type of its own. Where the Go
specification leaves the order of evaluation open, it follows gc's: a
Go-to-Go pass (`order/`) moves the calls gc makes before a statement's
other operands into variables first.

Use `cargo build --release` to distribute a program. The executable
carries the Go file names, line numbers and function names used by
`runtime.Caller`, logs and panic traces. Keep the generated Cargo profile's
`debug` setting, which the build reads them from. Run cargo in the generated
program's folder, or install it with `cargo install --path`: its
`.cargo/config.toml` stops the optimizer from merging calls on different Go
lines. When you run Cargo from another folder or set `RUSTFLAGS`, keep
the [Windows static runtime flag](#trying-the-translator-on-windows) on
Windows. If an optimized build lacks the position flags, Cargo warns and the
program leaves Go function names and lines out of crash reports because
they could be wrong. A build with rustc's `--remap-path-prefix` flag leaves
them out too; Cargo's own `trim-paths` keeps them. When only one crate gets
the flag, as with `cargo rustc -- --remap-path-prefix=…`, crash reports leave
out that crate's functions without saying so. The finished executable has no
symbol table or debug information. To keep both for a profiler or a debugger, build
with `CARGO_PROFILE_RELEASE_STRIP=none`.

You can edit the generated Rust, format it, or rename its folder. An edit
can move the Go lines, so a crash report that passes through a changed Rust
file leaves them out and names the file. Translate the program again to get
them back.

When a program dies of a nil pointer, the crash report's `[signal SIGSEGV…]`
line always says `addr=0x0`, where Go's gives the offset of the field the
program was reading. On Windows, its `code=` says whether the program was
reading or writing. That differs from Go's for some assignments, and on Intel
for some updates, such as `p.n++`.

In an optimized build, reading through a pointer that is neither nil nor valid
doesn't crash when nothing uses the value, as in `x := *p; _ = x`. `_ = *p`
does crash, as in Go. In any build, `&p.f` and `p[:]` don't crash for such a
pointer, though Go checks it there too, and neither does reading a value of
no size, such as a `struct{}`.

Debug builds use the compiler's line information directly. On macOS and
Windows, keep the build directory with the debug executable. If the
information is missing, the program warns once and reports no location.

On Windows, the compiler omits column numbers. When calls from different
Go lines share a Rust line, a [crash report can show `?:0`](https://github.com/tylerlaprade/go2rust/issues/689)
for that frame.

A sum is written as the Go wrote it on every processor, in a program and in the
translated standard library: `v.X*v.X + v.Y*v.Y` becomes
`((v.X * v.X) + (v.Y * v.Y))`. So on ARM a program can differ from Go's ARM
build, usually in the last digit, and by more where a later step magnifies it.
So can a product or quotient of complex numbers, which is made of such sums.

While a function's deferred calls run because it returns, its line in a crash
report is that of its closing brace, where Go often gives the `return`'s.

When an assignment written over several lines crashes, the report can name
[a different line of it](https://github.com/tylerlaprade/go2rust/issues/759)
than Go's does. The crash and its message are the same.

On Linux, a program can miss a `SIGPWR` or `SIGXCPU` sent from outside its
container if the signal arrives during a garbage collection while the kernel's
queue of signals is full.

When two parts of one statement would both panic, as in `s[5] == 1/zero`, the
program can report the other of the two panics. Calls still run in Go's order,
and a statement that doesn't panic gives Go's values.

Calling a value method on a nil `*T` through an interface always panics with
`value method main.T.F called using nil *T pointer`; where Go 1.27's compiler
can see which type the interface holds, Go says `invalid memory address or nil
pointer dereference` instead.

The name of a function literal written inside another function can differ from
Go's in a stack trace or `runtime.FuncForPC`: where Go inlines the function
around it, Go can say `main.main.func1.func1` for `main.main.func1.1`.

```bash
# Build tags come from GOFLAGS, as for go build
GOFLAGS=-tags=<tag,...> ./go2rust <dir> <output dir>

# One system's translation builds and runs on the others
tools/rules_cross.sh translate <dir>
tools/rules_cross.sh run <dir>

# Fixtures through the translator
tools/rules_fixtures.sh [fixture ...]

# Self-hosting: the translator translated by itself must translate its
# own source to the same Rust as the Go-built translator
tools/rules_selfhost.sh
```

It needs Go 1.27, whose standard library the runtime matches, and stops at
once when the `go` command is another release.

#### Trying the translator on Windows

Install Go 1.27, [Rust with MSVC](https://rust-lang.github.io/rustup/installation/windows-msvc.html)
and [vcpkg](https://learn.microsoft.com/en-us/vcpkg/get_started/get-started).
Set `VCPKG_ROOT` to the directory that contains `vcpkg.exe`.

In PowerShell, run these commands from the root of this repository.
The triplets in `rt/triplets` build the collector for large heaps and link it statically.
On an ARM64 PC, use `arm64-windows-gort` in the first command.

```powershell
& "$env:VCPKG_ROOT\vcpkg.exe" install --overlay-triplets=rt/triplets bdwgc:x64-windows-gort
rustup component add rustfmt
go build -o go2rust.exe ./cmd/go2rust
.\go2rust.exe ./tests/hello_world "$env:TEMP\hello"
Set-Location "$env:TEMP\hello"
cargo run
```

The program prints `Hello, World!`. Cargo links the collector and the
Microsoft C runtime into `hello_world.exe`. Copy just the executable to the
other Windows PC.

Cargo reads `.cargo/config.toml` when you run it from the generated crate
directory. If you build from another directory or set `RUSTFLAGS`, add
`-C target-feature=+crt-static` to your Windows Rust flags.

Windows support is experimental. A call to `syscall.NewCallback` or
`syscall.NewCallbackCDecl` panics.

### Supported targets

- `darwin/amd64`
- `darwin/arm64`
- `linux/amd64`
- `linux/arm64`
- `windows/amd64`
- `windows/arm64`

One translation covers every target above, whichever system wrote it.
A Go file with a build constraint becomes a module with
the matching `#[cfg]`, and everything the targets share is written
once. When the Go program does not compile for one of them, as when it
calls `syscall.Kill`, which Windows lacks, the Rust leaves that system out,
and the translator's warning gives the first file and line that stops it
there. `-targets linux/amd64,linux/arm64` names the targets instead, and
the translator then stops with Go's errors when the program does not
compile for one of them. Cargo refuses to build the Rust for a system it was
not translated for. The translator also names on stderr each of the program's Go
files that no target builds, such as `_freebsd.go`.

It self-hosts: built from its own Rust translation, it writes the same Rust
for all 139 packages of its source (go/types, go/parser,
x/tools/go/packages, encoding/json, os/exec and the rest of what they use)
as the Go-built translator does.

Its maps are Go's: `internal/runtime/maps`, Go's swiss map, is translated
from source, and the runtime calls it through a small adapter
(`rt/adapters/internal/runtime/maps.rs`). A translated program's map
behaves as Go's does when goroutines share it, when a range deletes from
it, and in the order a range visits it.

Its `reflect` is Go's, translated from source like the rest of the
standard library, over the runtime's hooks (`rt/src/native/reflect.rs`:
copying and zeroing values, maps, channels, `Select`, calls by Go's
register assignment, the functions `MakeFunc` and method values make).
`SliceOf`, `MapOf`, `FuncOf` and the other type makers find the
program's own types; a type the program does not have is made, and
reflect works with it, but the runtime panics, loudly, where a value of
it would need more than the type's abi data: in an interface that a
type assertion or `fmt` looks at, or as a map's key or element.

Channels keep their direction: `<-chan T` is `RecvChan<T>` and `chan<- T`
is `SendChan<T>`, types of their own as in Go, so a translated signature
reads `fn worker(jobs: RecvChan<Job>, results: SendChan<Result_>)`.

`recover()` stops a panic only in the deferred function's own call, as in
Go, also when the deferred call is a func value: a helper that a deferred
literal calls gets nil.

`//go:embed` works for a string, a `[]byte` and an `embed.FS`: the
translator copies the files into the crate, under `embed/`, and the
variable is made from them with `include_bytes!`.

### External Package Handling

The packages a program imports are transpiled with it, each into a Rust crate of its own. Files that use cgo are left out, and some packages with assembly [don't build yet](https://github.com/tylerlaprade/go2rust/issues/762).

## Example

**Input (Go):**

```go
package main

import "fmt"

func GetGreeting() string {
    return "Hello, World!"
}

func GetYear() int {
    return 2024
}

func main() {
    fmt.Println(GetGreeting())
    println(GetYear())
}
```

**Output (Rust):**

```rust
// Translated from Go by go2rust.

use super::*;
use go_fmt as fmt;
use gort::prelude::*;

pub fn GetGreeting() -> GoString {
    return GoString::lit("Hello, World!");
}

pub fn GetYear() -> isize {
    return 2024isize;
}

pub fn main_go() {
    fmt::Println(Variadic(gort::Slice::from(vec![Iface::new(GetGreeting())])));
    go_print(
        &[&{
            let t1 = GetYear();
            t1
        } as &dyn gort::Printable] as &[&dyn gort::Printable],
        true,
    );
}
```

## Philosophy

This transpiler uses a "make it work first, optimize later" approach. Apart from the differences listed above, the generated code does what the Go did, and users can optimize it later.

## Progress Tracking

The tables below describe the old translator in `go/`, which is being removed.

### Go Keywords (25 total)

| Keyword | Status |
|---------|--------|
| **`break` - Break statements** | ✅ |
| └ Direct `break` in switch and type-switch cases | ✅ |
| **`case` - Case clauses** | |
| └ Switch cases | ✅ |
| └ Select cases | ✅ |
| └ Type switch cases | ✅ |
| └ Type switches over temporary call results | ✅ |
| **`chan` - Channel types** | ✅ |
| └ Channels stored into slice and array elements, `chs[i] = make(chan int)` | ✅ |
| └ Channels printed with fmt, as an address or `<nil>` | ✅ |
| └ Channel struct fields with nil checks, send/receive, `len`, and `cap` | ✅ |
| └ Nil and closed channels: blocking on nil, panics on a closed send or a bad close, blocked senders panic on close | ✅ |
| └ `select` probes that don't wait on a receive blocked on the same channel | ✅ |
| └ A `select` sending on an unbuffered channel meets a `select` receiving from it | ✅ |
| └ Package-level channel globals initialized with `make` | ✅ |
| └ Channels carry pointer and channel handles, including nil pointers and package globals | ✅ |
| └ Channels of funcs: send function literals, named functions, method values and nil; receive, range and select callable func values | ✅ |
| └ Channels of maps carry the map itself: the receiver shares the sent map, and a nil map, or a receive from a closed channel once its buffer is drained, gives a nil map, through receives, comma-ok, `range`, `select` and every target a received map is stored in (#346) | ✅ |
| **`const` - Constants** | |
| └ Basic constants | ✅ |
| └ Const string equality expressions | ✅ |
| └ String constants passed to `strings.Builder` | ✅ |
| └ String constants in array/slice literals | ✅ |
| └ Iota enumerations | ✅ |
| └ Complex iota expressions | ✅ |
| └ Named iota-backed enum types, including struct fields, untyped literal fields, and underlying const widths | ✅ |
| └ Named integer constants passed to function and method parameters | ✅ |
| └ Named integer constants in binary expressions with typed peers | ✅ |
| └ Named integer bitwise compound assignments with constant RHS values | ✅ |
| └ External stdlib named-integer const expressions | ✅ |
| └ Cross-file package constants in compound assignments | ✅ |
| **`continue` - Continue statements** | ✅ |
| └ Unlabeled `continue` in `for init; cond; post` executes the post statement before continuing | ✅ |
| **`default` - Default clauses** | |
| └ Switch default | ✅ |
| └ Select default | ✅ |
| **`defer` - Defer statements** | ✅ |
| └ Methods with named returns and deferred result mutation | ✅ |
| └ Named return captures in deferred map writes | ✅ |
| └ Deferred field writes honor capture renames | ✅ |
| └ Deferred nested pointer field updates | ✅ |
| └ Defer statements inside select case bodies | ✅ |
| └ Slice arguments copied when the defer statement runs (GoSlice mode, the default) | ✅ |
| **`else` - Else clauses** | ✅ |
| **`fallthrough` - Fallthrough statements** | ✅ |
| **`for` - For loops** | |
| └ C-style for loops | ✅ |
| └ While-style loops | ✅ |
| └ Infinite loops | ✅ |
| └ Range loops (slice/map/string/channel, nil slices) | ✅ |
| └ Map ranges that assign existing variables (`for k, v = range m`), for scalar, struct and handle values (#367) | ✅ |
| └ Range value field access for pointer slices | ✅ |
| └ Range string values passed to string parameters, compared, used in string helpers, and appended | ✅ |
| └ Range string values reused in `[]string` literals | ✅ |
| └ Reference-style range values copied by short declarations | ✅ |
| └ Range string values captured by closures | ✅ |
| └ Wrapped string values from map ranges compare as owned strings | ✅ |
| └ Wrapped string values from map ranges copy into scalar map values | ✅ |
| └ Wrapped string values from map ranges insert as owned map keys | ✅ |
| └ Range struct values passed to function and method parameters | ✅ |
| └ Range stdlib-interface slice values used in calls, assignments, type switches, and assertions | ✅ |
| └ Stdlib-interface slice values compared with nil | ✅ |
| └ Range indexes passed to Go `int` parameters or assigned to Go `int` locals | ✅ |
| └ Range over integers | ✅ |
| **`func` - Functions** | |
| └ Basic functions | ✅ |
| └ Multiple return values | ✅ |
| └ `return f()` with f's results converted into interface results | ✅ |
| └ Method definitions | ✅ |
| └ Case-distinct methods that collapse to the same Rust name on one receiver | ✅ |
| └ Reassigned function and method parameters | ✅ |
| └ Tuple return reassignment to fields and parameters | ✅ |
| └ Method calls, including receiver self-calls | ✅ |
| └ Current receiver method calls with receiver-referencing arguments | ✅ |
| └ Method calls with function-literal arguments that capture the receiver | ✅ |
| └ Cross-file receiver mutability analysis | ✅ |
| └ Wrapped call results passed as method/function arguments | ✅ |
| └ Typed nil arguments passed to package functions | ✅ |
| └ Function-valued struct field calls | ✅ |
| └ Method selectors returning function values stay method calls | ✅ |
| └ Named slice, array and map types with a String method print through it | ✅ |
| └ Fields and methods of a parenthesized call, `(f()).s` and `(f()).m()` | ✅ |
| └ Pointer-receiver method values returned or assigned as `func` values | ✅ |
| └ Value-receiver method values copy their receiver when made, through pointers and embedded fields | ✅ |
| └ `defer x.M()` and `go x.M()` evaluate the receiver at the statement | ✅ |
| └ Method expressions called directly, `R.Times(r, 3)` and `(*R).Add(&r, 5)` | ✅ |
| └ Methods of a defined function type, `type Op func(int, int) int`, as method values and method expressions and on fields | ✅ |
| └ Named function type conversions | ✅ |
| └ Cross-package named function type conversions | ✅ |
| └ Function type aliases with imported interface parameters | ✅ |
| └ Function type aliases with pointer returns | ✅ |
| └ Function literals/closures with scoped nested captures | ✅ |
| └ Function literal named result parameters | ✅ |
| └ Function variables and higher-order function values | ✅ |
| └ Function values lower as shared `Fn` closures: copies are independent, and recursive calls work | ✅ |
| └ Function parameters forwarded to function/method parameters | ✅ |
| └ Function values stored in map literals | ✅ |
| └ Package function selectors assigned to function fields | ✅ |
| └ Function-typed named returns and deferred assignments | ✅ |
| └ Instantiated generic function type aliases | ✅ |
| └ Focused type-parameter constraints in concrete helper signatures such as `S ~[]T, T ~string` | ✅ |
| └ Assignment from function return values | ✅ |
| └ Variadic functions | ✅ |
| └ Single tuple-result argument in direct variadic calls with predeclared scalar or string variadic elements; fixed `any` scalars/strings and concrete struct `error` values are converted | ✅ |
| └ Cross-file variadic function calls | ✅ |
| └ Imported transpiled package variadic calls | ✅ |
| └ Address-of selector fields passed as fixed variadic arguments | ✅ |
| **`go` - Goroutines** | ✅ |
| └ A plain program can split a [loop that fills a new list](cmd/go2rust/testdata/plain/goroutines/rows/main.go) across scoped threads. Each worker computes its own elements and the caller waits for all of them. | ✅ |
| └ Worker pool pattern with channels | ✅ |
| └ Method receiver captures with deferred receiver calls | ✅ |
| └ Function-typed parameter captures | ✅ |
| └ Slice arguments copied when the go statement runs (GoSlice mode, the default) | ✅ |
| └ `go once.Do(func() {...})` and other method calls taking a closure | ✅ |
| **`goto` - Goto statements** | ✅ (basic top-level, for and range loop-body label patterns) |
| **`if` - If statements** | |
| └ Basic if | ✅ |
| └ If with init statement | ✅ |
| └ If-else chains | ✅ |
| **`import` - Imports** | |
| └ Single imports | ✅ |
| └ Multiple imports | ✅ |
| └ Package aliases | ✅ |
| └ Blank imports | ✅ |
| └ Stdlib type signatures | ✅ |
| └ Stdlib method stubs from selector type information | ✅ |
| └ Stdlib pointer method calls from indexed and range receivers | ✅ |
| └ Stdlib `os.File` direct method stubs from external package returns | ✅ |
| └ Stdlib package function/constant/variable stubs | ✅ |
| └ Stdlib package variadic stub calls | ✅ |
| └ Stdlib package stub calls from wrapped range variables | ✅ |
| └ Stdlib package stub calls preserve pointer handle arguments | ✅ |
| └ Stdlib typed constants as indexes | ✅ |
| └ Shared stdlib stubs across transpiled dependency crates | ✅ |
| └ Shared context/channel helpers across transpiled dependency crates | ✅ |
| └ `context.Context` helpers implement formatting traits for generated structs and format calls | ✅ |
| └ `context.Context.Err` returns boxed error handles | ✅ |
| └ Stdlib concrete values passed to stdlib interface parameters | ✅ |
| └ Stdlib concrete values passed to stdlib interface parameters across transpiled package calls | ✅ |
| └ Stdlib interface map range keys passed to interface parameters | ✅ |
| └ Stdlib interface map range keys reused as map keys | ✅ |
| └ Stdlib interface field copies | ✅ |
| └ Stdlib interface selector type assertions | ✅ |
| └ Stdlib interface indexed type assertions | ✅ |
| └ `w.(io.StringWriter)` on an `io.Writer`, the fast path `io.WriteString` takes | ✅ |
| └ Stdlib interface range-value short declarations | ✅ |
| └ Stdlib interface range values used in slice literals | ✅ |
| └ Stdlib pointer field stubs without nested wrappers | ✅ |
| └ Concurrent stdlib selector string comparisons | ✅ |
| **`interface` - Interface types** | |
| └ Interface definitions | ✅ |
| └ Interface embedding (methods inherited from embedded interfaces are callable on the outer trait object) | ✅ |
| └ Structs embedding io.Writer or another interface of a package translated from source forward its methods | ✅ |
| └ Interfaces embedded through another interface (`Deep` embeds `Outer`, which embeds `Inner`) convert to each one | ✅ |
| └ Empty interface{} | ✅ |
| └ Named empty interfaces and aliases of interface{} | ✅ |
| └ Interfaces named like Rust imports (Display, Debug, Formatter, Any) | ✅ |
| └ Named `any` returns default to nil | ✅ |
| └ Selector fields returned as `any` preserve the interface handle | ✅ |
| └ Existing `any` values assigned to `any` fields preserve the interface handle | ✅ |
| └ Empty struct literals with `any` fields default to nil | ✅ |
| └ Concurrent `any` and local-interface fields/globals use `Send + Sync` trait objects | ✅ |
| └ Local interface values clone, store, return, compare, and work with `slices.Contains` via generated trait-object helpers | ✅ |
| └ Interface comparisons against concrete package-global pointers | ✅ |
| └ Interface values holding structs, arrays, defined types or pointers compare their dynamic values | ✅ |
| └ Interface values holding another package's defined types, including a function's own types, print, copy and compare | ✅ |
| └ Interface values holding a struct type declared in a function compare | ✅ |
| └ Pointers to numbers, strings, bools and named collections held in interfaces print as fmt prints them | ✅ |
| └ Values of an interface and of one it is assignable to compare (`Outer == Inner`) | ✅ |
| └ Values of interfaces with the same methods, neither embedding the other, convert, compare and call their methods | ✅ |
| └ Typed constants passed to local interface parameters | ✅ |
| └ Variadic `any` arguments | ✅ |
| └ Interface implementations | ✅ |
| └ Type assertions | ✅ |
| └ Interface-to-interface assertions on a range variable, `x.(Named)` for x ranging over a `[]Describer` | ✅ |
| └ Anonymous method-set interface assertions with multiple concrete implementors | ✅ |
| └ Interface literals with methods as types: `chan interface{ m() }`, variables, fields, parameters, results, elements | ✅ |
| └ `any(x)` conversions feeding type assertions | ✅ |
| └ Static `any(x).(interface{...})` assertions when TypeInfo proves implementation | ✅ |
| └ Stdlib concrete pointer literals and values returned as stdlib interface types | ✅ |
| └ Stdlib interface selector type assertions | ✅ |
| └ Imported transpiled interfaces implemented by current-package concrete types | ✅ |
| └ Boxed error values asserted back to `error` | ✅ |
| └ Wrapped `error` arguments and sentinel comparisons | ✅ |
| └ `errors.Is`, `==` and `switch` compare comparable value error types by value (not yet: types holding interface fields, or used through pointers) | ✅ |
| └ Concrete values implementing `error` passed to `error` parameters | ✅ |
| └ Conversions and calls giving a type that implements `error`, passed to another package's, a method's or a function value's `error` parameter | ✅ |
| └ Package-qualified stdlib concrete error variables passed to `error` parameters | ✅ |
| └ `Error()` calls on wrapped `error` interface values and fields | ✅ |
| └ Error selector fields returned through `error` results | ✅ |
| └ Error values sent, received, and returned through channels | ✅ |
| └ Error values stored, assigned, looked up, appended, and ranged through slices and maps | ✅ |
| └ Pointers to error variables, `defer wrap(&err)` reading and assigning `*err` | ✅ |
| └ Error slices allocated with `make` in inferred local declarations | ✅ |
| └ Structs embedding the predeclared `error` interface | ✅ |
| └ Type switches, including nil, selector pointer, and stdlib named-slice cases | ✅ |
| └ Unreachable code after a switch, type switch or select whose every case returns | ✅ |
| **`map` - Map types** | |
| └ Map types | ✅ |
| └ Map literals | ✅ |
| └ Map operations (insert, delete) | ✅ |
| └ Delete through selector map fields | ✅ |
| └ Selector map fields in lookup, comma-ok, and range contexts | ✅ |
| └ Selector map field short declarations preserve map-header copy semantics | ✅ |
| └ Promoted embedded pointer map fields in replacement assignments and indexed pointer expressions | ✅ |
| └ Map assignments through captured closure variables | ✅ |
| └ Map assignment keys reused by inserted values | ✅ |
| └ Wrapped map ranges drop map borrows before loop bodies | ✅ |
| └ Wrapped map range values used as lookup/delete keys | ✅ |
| └ Owned map range keys used in comma-ok lookups | ✅ |
| └ Owned map range keys passed to calls and stored as map values | ✅ |
| └ Map access with existence check | ✅ |
| └ Comma-ok map access with typed zero values | ✅ |
| └ Wrapped call results as map lookup keys | ✅ |
| └ Handle-shaped map lookup values passed as call arguments | ✅ |
| └ Pointer keys in map literals and lookups | ✅ |
| └ Unnamed struct keys (`map[struct{ x, y int }]bool`), including nested unnamed struct fields and keys typed through a package-level struct alias; not yet a struct alias used in a typed `var` or mixed with the same struct written inline (#332) | ✅ |
| └ Struct keys with float fields, where `-0` and `+0` are one key (#349) | ✅ |
| └ Array-of-struct keys (`map[[2]K]string`), including unnamed struct elements and arrays of arrays, printed element by element (#363) | ✅ |
| └ Pointer keys and values in `make(map)`, address-of literal map writes, and slice-range pointer key lookups | ✅ |
| └ Interface keys (`map[any]V`), keyed by the value the interface holds: plain values, complex numbers, structs, arrays of booleans, numbers and strings, pointers, channels and nil, in literals, lookups, writes, deletes and ranges; not yet arrays of pointers or structs (#470), nor `int` and `int64` holding one value as two keys (#459) | ✅ |
| └ Pointer map values assigned from selector fields preserve handle aliasing | ✅ |
| └ Concrete values in named-interface map literals box into interface value slots | ✅ |
| └ Named integer values in map literals, writes, lookups, and comma-ok zero values | ✅ |
| └ Range indexes assigned into Go `int` map values | ✅ |
| └ Struct keys with named integer fields across split modules | ✅ |
| └ Struct keys with a field of a defined array type (`type Pair [2]Point`), named or unnamed, including arrays of pointers compared by identity (#344). A field of a defined array of defined arrays, `type Grid [2]Pair`, needs #402 | ✅ |
| └ Append results assigned into map slice values | ✅ |
| └ Nested range over map slice values | ✅ |
| └ Map range slice values assigned to local slices | ✅ |
| └ Owned map-range keys reused after map assignments | ✅ |
| └ Map iteration (for range) | ✅ |
| └ Map printing (sorted keys, Go 1.12+) | ✅ |
| **`package` - Packages** | |
| └ Main package | ✅ |
| └ Library packages | ✅ |
| └ Package-level variable initialization | ✅ |
| └ Package-level error initialization | ✅ |
| └ Package-level map literal initialization | ✅ |
| └ Package-level named slice declarations | ✅ |
| └ Package-level inferred arrays of anonymous structs | ✅ |
| └ Package-level channel globals initialized with `make` | ✅ |
| └ Package-level pointer globals initialized from constructor calls | ✅ |
| └ Package-level slice snapshots assigned to locals | ✅ |
| └ Direct dereference of package-level pointer globals | ✅ |
| └ Field access through package-level pointer globals | ✅ |
| └ Exported package globals from transpiled dependency crates keep their Go names and public visibility | ✅ |
| └ Method calls on exported pointer globals from transpiled dependency crates | ✅ |
| └ Init functions | ✅ |
| └ Multi-file packages with cross-file types, methods, maps, slices, and function variables | 🚧 |
| └ Package-scoped generated helpers for multi-file stdlib/time/context types | ✅ |
| └ Stdlib helper types crossing dependency crate boundaries use shared stub crate identities | ✅ |
| └ Workspace-wide wrapper selection for transpiled external packages | ✅ |
| **`range` - Range clauses** | |
| └ Array/slice range, including nil slices | ✅ |
| └ Map range | ✅ |
| └ String range | ✅ |
| └ String range over a struct field, an element, a map entry, a concatenation, an assertion or a pointee | ✅ |
| └ String range runes in rune call arguments, switches, and integer comparisons | ✅ |
| └ Range indexes assigned into Go `int` map values | ✅ |
| └ Range indexes passed to Go `int` parameters | ✅ |
| └ Range string values from slice fields in comparisons, string helpers, and append calls | ✅ |
| └ Reference-style range values copied by short declarations | ✅ |
| └ Pointer range values returned as handles | ✅ |
| └ Wrapped string values from map ranges insert as owned map keys | ✅ |
| └ Owned map-range keys remain usable after map assignments | ✅ |
| └ Owned map-range keys remain usable after calls and map value stores | ✅ |
| └ Range stdlib-interface slice values used in calls, assignments, type switches, and assertions | ✅ |
| └ Stdlib-interface slice values compared with nil | ✅ |
| └ Channel range | ✅ |
| └ Assigning receives: `case x, ok = <-ch` and `for x = range ch` into variables, fields, elements and map entries | ✅ |
| **`return` - Return statements** | |
| └ Single return values | ✅ |
| └ Multiple return values | ✅ |
| └ Named returns | ✅ |
| └ Predeclared Copy scalar return slots lower to bare Rust scalar types | ✅ |
| └ Tail-position returns emit Rust tail expressions without `return` or `;` | ✅ |
| └ Slice and map literal returns | ✅ |
| **`select` - Select statements** | ✅ |
| └ Returning from select communication and default cases | ✅ |
| **`struct` - Struct types** | |
| └ Struct definitions | ✅ |
| └ Struct literals | ✅ |
| └ Comparable struct literals in equality expressions | ✅ |
| └ Structs with an `error` field in `==` and as map keys | ✅ |
| └ Fields whose names differ only in case (`n` and `N`), except `main` and `init` beside `Main` and `Init` (#387) | ✅ |
| └ Channel fields in struct literals | ✅ |
| └ Selector-qualified struct literals (`pkg.Type{}`) | ✅ |
| └ Stdlib struct field stubs from selector type information | ✅ |
| └ Field access | ✅ |
| └ Owned selector field returns and arguments | ✅ |
| └ Owned selector field short declarations | ✅ |
| └ Selector scalar and struct fields copy with Go value semantics | ✅ |
| └ Embedded fields | ✅ |
| └ Embedded predeclared `error` promotion | ✅ |
| └ Embedded method promotion from transpiled dependency packages | ✅ |
| └ Anonymous structs | ✅ |
| └ Anonymous structs held in interfaces: type switch cases, assertions, copies and `%T`, within one package | ✅ |
| └ Nested structs/slices/maps/interfaces and anonymous struct function boundaries | ✅ |
| └ Struct fields containing map values with `any` contents | ✅ |
| └ Struct tags | ✅ |
| **`switch` - Switch statements** | |
| └ Basic switch | ✅ |
| └ Type switch | ✅ |
| └ Fallthrough | ✅ |
| **`type` - Type definitions** | |
| └ Struct types | ✅ |
| └ Type aliases | ✅ |
| └ Type definitions | ✅ |
| └ Types in parentheses in a type declaration, `type twin (pair)` and `type failures [](error)` | ✅ |
| └ Go type names that collide with Rust prelude types are escaped in generated Rust | ✅ |
| └ Named scalar newtypes usable across generated modules | ✅ |
| └ Named scalar equality comparisons | ✅ |
| └ Scalar type definitions declared in a function | ✅ |
| └ Function-local scalar types that share a name with another type | ✅ |
| └ Instantiated generic function type aliases | ✅ |
| └ Generic functions and types, written once per instantiation | ✅ |
| └ Generics, including `slices` functions, instantiated with a type declared in a function | ✅ |
| └ Generic functions of the program's other packages, copied into their callers and written for each type; one that reads a variable of its package stays a Rust generic | ✅ |
| └ Numeric conversions from literals and expressions | ✅ |
| └ Numeric conversions from named integer values | ✅ |
| └ Untyped constants assigned to byte-sized slots | ✅ |
| └ Named slice type definitions in methods, parameters, ranges, indexing, append, and field method arguments | ✅ |
| └ Named slice type definitions in package globals | ✅ |
| └ Interface types | ✅ |
| **`var` - Variable declarations** | |
| └ Basic var declarations | ✅ |
| └ Package-qualified local zero values | ✅ |
| └ Package-level declarations and initializer order | ✅ |
| └ Package-level fixed and inferred array declarations | ✅ |
| └ Package-level inferred anonymous struct array declarations | ✅ |
| └ Package-level map snapshots assigned to locals | ✅ |
| └ Package-level slice snapshots assigned to locals | ✅ |
| └ Short declarations (:=) | ✅ |
| └ Selector slice field short declarations | ✅ |
| └ Blank identifier (_) | ✅ |
| **Arrays & Slices** | |
| └ Fixed arrays | ✅ |
| └ Fixed array literals with omitted trailing zero values | ✅ |
| └ Fixed array zero values above Rust's built-in `Default` array sizes | ✅ |
| └ Slices | ✅ |
| └ Array/slice literal elements from wrapped call results | ✅ |
| └ Array/slice/map literals passed to package functions | ✅ |
| └ Slice operations | ✅ |
| └ Append into indexed slice elements inside arrays/slices | ✅ |
| └ Append slice values into nested slices | ✅ |
| └ Assignment into nested indexed slice elements | ✅ |
| └ Tuple-return assignments into indexed slice elements | ✅ |
| └ `cap` on wrapped slice fields | ✅ |
| └ Range over wrapped call results and pointer-to-array targets | ✅ |
| └ Named integer values as array/slice indexes | ✅ |
| └ Parallel slice element swaps | ✅ |
| └ Parallel slice-expression assignments into wrapped fields | ✅ |
| └ Concurrent indexed byte compound assignments | ✅ |
| **Operators** | |
| └ Binary operators (+, -, *, /, etc.) | ✅ |
| └ Complex nested expressions with function calls, indexing, fields, pointers, assertions, and channel receives | ✅ |
| └ Unary NOT and conditions on wrapped bools | ✅ |
| └ Concurrent binary comparisons with bare `len`/`cap` operands | ✅ |
| └ Binary `len`/`cap` operands with typed `int` peers | ✅ |
| └ Untyped constants compared with named and typed integer operands | ✅ |
| └ Cross-file named integer conversions from wrapped calls | ✅ |
| └ Named integer bitwise expressions and same-type `^=` assignment | ✅ |
| └ Assignment operators (=, +=, etc.) | ✅ |
| └ Increment/decrement (++, --) | ✅ |
| └ Address-of (&) | ✅ |
| └ Dereference (*) | ✅ |
| **Pointers** | |
| └ Pointer types (*T) | ✅ |
| └ Address-of operator | ✅ |
| └ Dereference operator | ✅ |
| └ Pointers to numbers, strings and bools print as an address, or `<nil>` | ✅ |
| └ Pointer aliasing | ✅ |
| └ Pointer receiver nil comparisons and pointer variable call arguments | ✅ |
| └ Methods called on a nil pointer that hand the receiver to a nil-safe method first, as `l = l.get()` | ✅ |
| └ Pointer receivers stored in pointer fields | ✅ |
| └ Pointer receiver dereference assignment (`*p = T{...}`) | ✅ |
| └ Address-of struct literals in multi-name short declarations | ✅ |
| └ Address-of composite literals passed to pointer parameters | ✅ |
| └ Address-of local values passed to pointer parameters | ✅ |
| └ Address-of selector fields passed to pointer parameters | ✅ |
| └ Pointer type assertions passed to pointer parameters | ✅ |
| └ Address-of slice elements with named integer indexes | ✅ |
| └ Address-of struct fields and slice elements | ✅ |
| └ Compound assignment through a pointer to a slice or array element | ✅ |
| └ Declared pointers to slice elements | ✅ |
| └ Field access through ranged slice pointers | ✅ |
| └ `*p` of a pointer to a slice printed and put in an interface | ✅ |
| **String Operations** | |
| └ String concatenation (+) | ✅ |
| └ String += operator | ✅ |
| └ String += from wrapped formatted string calls | ✅ |
| └ Returning string constants from string functions | ✅ |
| └ Package string constants as map keys | ✅ |
| └ String comparisons | ✅ |
| └ Byte comparisons with character literals | ✅ |
| └ Raw string literals | ✅ |
| └ `len` on string literals in slice bounds | ✅ |
| └ `[]byte`/`[]rune` conversions from selector expressions | ✅ |
| **Closures & Anonymous Functions** | |
| └ Function literals | ✅ |
| └ Closure variable capture | ✅ |
| └ Function literal named result parameters | ✅ |
| └ Struct literal field keys are excluded from closure capture | ✅ |
| └ Methods on named function types | ✅ |
| └ Recursive closure assignment through function variables | ✅ |
| └ Closures that call captured pointer receivers through `func` parameters | ✅ |
| └ Anonymous function calls | ✅ |
| └ Cross-file function variables | ✅ |
| └ Capture analysis framework | ✅ |
| **`defer` - Defer statements** | |
| └ Basic defer | ✅ |
| └ Multiple defers (LIFO order) | ✅ |
| └ Defer with closures | ✅ |
| └ Defer stack management | ✅ |
| └ `recover()` gives back the value a panic was raised with, with goroutines or without | ✅ |
| └ `err = r.(error)` of a recovered value | ✅ |

### Standard Library Functions

| Function | Status |
|----------|--------|
| **Built-in functions** | |
| └ `println` | ✅ |
| └ `len` | ✅ |
| └ `cap` | ✅ |
| └ `len`/`cap` passed to Go `int` parameters | ✅ |
| └ `len`/`cap` short declarations as Go `int` values | ✅ |
| └ `len`/`cap` var declarations as Go `int` values | ✅ |
| └ `min`/`max` over ordered basic values | ✅ |
| └ `append` | ✅ |
| └ `append` expansion from selector slice fields | ✅ |
| └ `copy` | ✅ |
| └ `make` | ✅ |
| └ `delete` | ✅ |
| └ `new` | ✅ |
| **`fmt` package** | |
| └ `fmt.Println` | ✅ |
| └ `fmt.Printf` | ✅ |
| └ `fmt.Sprintf` | ✅ |
| └ `fmt.Sprintf("%v", selectorSlice)` | ✅ |
| └ `fmt.Sprintf("%s", []*T)` when `T` implements `String() string` | ✅ |
| └ Slices and maps of an interface holding `*T` values whose `String` the program declares | ✅ |
| └ `fmt.Errorf` | ✅ |
| └ `fmt.Append`, `fmt.Appendf`, `fmt.Appendln` | ✅ |
| └ `fmt.Fprintln` | ✅ |
| └ `fmt.Fprintf` | ✅ |
| └ `%w` error formatting | ✅ |
| └ `%T` type-name formatting in errors | ✅ |
| └ Dynamic-format `panic(fmt.Errorf(...))` | ✅ |
| └ `%+v` debug and `%#x` alternate hex formatting | ✅ |
| └ `%x`/`%X` byte formatting | ✅ |
| └ Nil slice fields as `[]` (`%v`, `%d`, `%s`, `%q`, Print, Println, Sprint), read through a variable, a pointer, an element or a field; not yet a field promoted from an embedded struct, or one of a call's result or a map entry | ✅ |
| └ Nil `[]byte` variables and fields under `%x`, `%s` and `string(b)` | ✅ |
| └ Slices of errors, `[]error` | ✅ |
| **`strings` package** | |
| └ `strings.ToUpper` | ✅ |
| └ `strings.ToLower` | ✅ |
| └ `strings.TrimSpace` | ✅ |
| └ `strings.TrimSpace` on string slice expressions | ✅ |
| └ `strings.TrimSpace` on `[]string` index expressions | ✅ |
| └ `strings.Title` | ✅ |
| └ `strings.Contains` | ✅ |
| └ `strings.Index` / `strings.LastIndex` / `strings.IndexAny` | ✅ |
| └ `strings.Count` | ✅ |
| └ `strings.Compare` / `strings.Cut` | ✅ |
| └ `strings.HasPrefix` / `strings.HasSuffix` | ✅ |
| └ Dynamic `strings` arguments with package const separators | ✅ |
| └ `strings.Split` / `strings.Join` / `strings.Fields` | ✅ |
| └ `strings.Replace` / `strings.ReplaceAll` | ✅ |
| └ `strings.Repeat` | ✅ |
| └ `strings.EqualFold` | ✅ |
| └ `strings.Trim` / `strings.TrimLeft` / `strings.TrimRight` | ✅ |
| **`strconv` package** | |
| └ `strconv.Itoa` | ✅ |
| └ `strconv.Atoi` | ✅ |
| └ `strconv.FormatFloat` / `strconv.FormatInt` | ✅ |
| **`math` package** | |
| └ `math.Pi` / `math.E` | ✅ |
| └ `math.Sqrt` | ✅ |
| └ `math.Pow` | ✅ |
| └ `math.Max` / `math.Min` | ✅ |
| **`math/rand` package** | |
| └ `rand.Seed`, `rand.Intn`, `rand.Float64` | ✅ |
| └ Translated from source: `rand.New(rand.NewSource(n))` gives Go's own sequence | ✅ |
| **`math/rand/v2` package** | |
| └ Translated from source: `rand.New` over `NewPCG` and `NewChaCha8` gives Go's own sequences; `IntN`, `N` of a predeclared integer type, `Perm`, `Shuffle`, the distributions | ✅ |
| └ `rand.N` of a defined integer type such as `time.Duration` | ✅ |
| **`encoding/csv` package** | |
| └ Translated from source: `csv.NewReader` with quoted, multiline and commented records, `Comma`, `FieldPos`, `*csv.ParseError`; `csv.NewWriter` quoting | ✅ |
| **`hash/fnv` package** | |
| └ Translated from source: `fnv.New32a`, `New64a`, `New128a` and the rest as `hash.Hash32` / `hash.Hash64` | ✅ |
| **`hash/crc32` and `hash/adler32` packages** | |
| └ Translated from source: `crc32.ChecksumIEEE`, `Checksum` with `MakeTable(crc32.Castagnoli)`, `NewIEEE`, `adler32.Checksum` and `New` | ✅ |
| **`unicode/utf16` package** | |
| └ Translated from source: `utf16.Encode`, `Decode`, `EncodeRune`, `AppendRune` | ✅ |
| **`encoding/hex` package** | |
| └ Translated from source: `hex.EncodeToString`, `DecodeString`, `Dump`, `Dumper`, `InvalidByteError` | ✅ |
| **`encoding/json` package** | |
| └ `json.Marshal` for structs with exported basic fields | ✅ |
| └ `json.Marshal` for struct `map[string]string` fields with `omitempty` | ✅ |
| └ `json.Marshal` for named scalar, `[]string`, and `map[string][]byte` struct fields | ✅ |
| **`encoding/base64` package** | |
| └ Translated from source: `StdEncoding`, `URLEncoding`, `RawStdEncoding`, `RawURLEncoding` encode and decode | ✅ |
| **`encoding/binary` package** | |
| └ Translated from source: `BigEndian` / `LittleEndian`, varints, `binary.Write` of fixed-size values | ✅ |
| **`path` package** | |
| └ Translated from source: `path.Join`, `Clean`, `Split`, `Base`, `Dir`, `Ext`, `Match` | ✅ |
| **`crypto/sha256` package** | |
| └ Translated from source: `sha256.Sum256`, `Sum224`, `New` and `New224` as a `hash.Hash` | ✅ |
| **`crypto/md5`, `crypto/sha1`, `crypto/sha512` and `crypto/subtle` packages** | |
| └ Translated from source: `md5.Sum`, `sha1.Sum`, `sha512.Sum512`/`Sum384`/`Sum512_256`, each `New` as a `hash.Hash`, `subtle.ConstantTimeCompare` | ✅ |
| └ `crypto/hmac` | ❌ |
| **`crypto/rand` package** | |
| └ Translated from source over the system's randomness: `Read`, `Reader`, `Text`, `Int`, `Prime` | ✅ |
| **`compress/gzip` and `compress/flate` packages** | |
| └ Translated from source: `gzip.NewWriter`/`NewWriterLevel` with header `Name` and `Comment`, `gzip.NewReader` with its header and checksum errors, `flate.NewWriter` at every level, `flate.NewReader` | ✅ |
| **`compress/zlib`, `encoding/base32` and `encoding/pem` packages** | |
| └ Translated from source: `zlib.NewWriterLevel`/`NewReader` with checksum and header errors, `base32.StdEncoding`/`HexEncoding`/`NewEncoding` with or without padding, `pem.Encode`/`EncodeToMemory`/`Decode` with headers | ✅ |
| **`html` package** | |
| └ Translated from source: `html.EscapeString`, `UnescapeString` with named, decimal and hex entities | ✅ |
| **`text/scanner`, `encoding/ascii85` and `image/color` packages** | |
| └ Translated from source: `scanner.Scanner` with `TokenString`, `ascii85.Encode`/`Decode`, `color.RGBA`/`NRGBA` and the color models | ✅ |
| **`math/big` package** | |
| └ Translated from source: `Int` arithmetic, `Exp`, `ModInverse`, `GCD`, `ProbablyPrime`, `SetString`/`Text` in any base, and `Rat` | ✅ |
| **`log` package** | |
| └ Translated from source: the standard logger and `log.New` with prefixes, flags, `Lmsgprefix`, the date and time header, `Panic*` and `Fatal*` | ✅ |
| **`net/url` package** | |
| └ Translated from source: `url.Parse` with user info, ports and fragments, `Query`, `Values`, `QueryEscape`/`PathEscape`, `ResolveReference`, `JoinPath`, `*url.Error` | ✅ |
| **`regexp` package** | |
| └ `regexp.MustCompile` + basic `FindAllString` (`\d+` and literal matches) | ✅ |
| └ Alternations with literal branches, `ab\|cd`, `(GET\|POST)`, `("[^"]*"\|\S+)` | ✅ |
| └ `ReplaceAllString` templates with `${name}`, `Split`, `(?i)`, `(?m)` and lazy repetition | ✅ |
| └ `MatchString`, `FindStringSubmatch`, and `ReplaceAllString` for supported patterns | ✅ |
| **`reflect` package** | |
| └ `reflect.TypeOf` struct field metadata and `StructTag.Get` | ✅ |
| └ `reflect.StructTag(string).Get` conversions | ✅ |
| └ Pointer conversions to reflected struct header stand-ins | ✅ |
| **`unsafe` package** | |
| └ `unsafe.Sizeof` / `unsafe.Alignof` for Rust representation layout | ✅ |
| └ `unsafe.Sizeof` in integer comparisons and conversions | ✅ |
| └ `unsafe.Offsetof` for go/types-proven struct field selectors | ✅ |
| └ `unsafe.Add` as typed unsafe-pointer address arithmetic | ✅ |
| └ `unsafe.String` / `unsafe.Slice` for supported byte-slice and string-data paths | ✅ |
| └ `unsafe.SliceData` / `unsafe.StringData` address and `GoPtr` provenance paths | ✅ |
| └ Named `unsafe.Pointer` definitions round-trip through `uintptr` and `any` | ✅ |
| **`errors` package** | |
| └ `errors.New` | ✅ |
| └ Package-level `errors.New` values | ✅ |
| └ Custom error types | ✅ |
| └ Type assertions on errors | ✅ |
| └ Error handle arguments and equality comparisons | ✅ |
| **`flag` package** | |
| └ `flag.String` / `flag.Parse` default values | ✅ |
| **`time` package** | |
| └ `time.Unix`, `Time.UTC`, `Time.Add`, `Time.Unix`, `Time.UnixNano` | ✅ |
| └ `time.NewTimer` plus `Timer.C` receive and `Timer.Stop` | ✅ |
| └ `time.After` timeout channels | ✅ |
| └ `time.NewTicker` plus `Ticker.C` receive and `Ticker.Stop` | ✅ |
| └ `time.Tick` periodic channels | ✅ |
| └ `time.Duration` unit expressions in assignments and comparisons | ✅ |
| └ Local time: `time.Now` formatting, `time.Parse` with numeric offsets and `time.LoadLocation`, through the `TZ` variable and the zone files | ✅ |
| **`context` package** | |
| └ `context.Background`, `context.WithTimeout`, `context.WithCancelCause`, `Context.Done`, `Context.Err`, cancel funcs | ✅ |
| └ `context.Context` formatting through generated helper `Display`/`Debug` traits | ✅ |
| └ `context.WithValue` / `Context.Value` with keys of the program's own types, and printing a value context | ✅ |
| **`os` package** | |
| └ `os.Args` read access | ✅ |
| └ `os.Create` / `os.Remove` plus file `WriteString` / `Close` | ✅ |
| **`sort` package** | |
| └ `sort.Strings` | ✅ |
| └ `sort.Slice` / `sort.SliceStable` / `sort.SliceIsSorted`, with Go's order of equal elements | ✅ |
| **`slices` package** | |
| └ `slices.Sort` / `slices.SortFunc` / `slices.Contains` | ✅ |
| └ `slices.Clone` / `slices.Clip` | ✅ |
| **`sync` package** | |
| └ `sync.WaitGroup` | ✅ |
| └ Zero-value `sync.WaitGroup` struct fields | ✅ |
| └ `sync.Mutex` | ✅ |
| └ Direct `sync.Mutex.Unlock` after `Lock` | ✅ |
| └ `sync` imported under another name (`import s "sync"`), and a local `*sync.Mutex` declared nil and assigned later (#398) | ✅ |
| └ `sync.Once` | ✅ |
| └ `sync.Once.Do` callbacks that initialize receiver fields | ✅ |
| └ `sync.OnceFunc` / `sync.OnceValue` / `sync.OnceValues` | ✅ |
| └ `sync.Cond` `Wait` / `Signal` / `Broadcast` over a `Mutex` or `RWMutex` | ✅ |
| └ Pointers to `WaitGroup`, `RWMutex`, `Once` and `Cond`: nil, compared, returned, and held in fields, maps and slices | ✅ |
| **`sync/atomic` package** | |
| └ `atomic.AddInt64` / `atomic.LoadInt64` | ✅ |
| └ `atomic.LoadUint32` / `atomic.StoreUint32` | ✅ |
| └ `atomic.Uint64` `Load` / `Store` / `CompareAndSwap` | ✅ |
| **`strings` (Builder)** | |
| └ `strings.Builder` | ✅ |
| └ `Builder.WriteString` with string constants | ✅ |
| └ `Builder` methods on short-declared `strings.Builder{}` values | ✅ |
| └ `Builder.String` returns in concurrent mode | ✅ |

### XFAIL Tests (Expected Failures)

The `tests/XFAIL/` directory contains tests for features not yet implemented. These tests:

- **Document the roadmap**: Each XFAIL test represents a planned feature
- **Enable TDD workflow**: Write the Go code you want to support, then implement the transpiler
- **Auto-promote when ready**: If an XFAIL test starts passing, it automatically moves to the main test suite
- **Fail CI on unexpected passes**: Prevents accidental feature implementation without proper review

### Contributing XFAIL Tests

To report an unimplemented or broken feature, create a pull request adding `tests/XFAIL/feature_name/main.go` with compilable, deterministic Go code.

Run `./test.sh feature_name` to generate the snapshots and register the fixture in `tests.bats`. If the legacy translator passes the test, the script moves the fixture to `tests/` and updates its registration. Commit `tests.bats` and the fixture directory together.
