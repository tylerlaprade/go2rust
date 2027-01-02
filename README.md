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

The output needs nothing else from go2rust, so you can move it to another folder or machine and build it there. Your packages keep their Go paths. `vendor/` holds the packages of other modules, and `vendor/go/` holds the runtime and the parts of Go's library that your packages can reach; what they can't is left out. In `use` lines, a package's name is made from its import path: `github.com/gin-gonic/gin` is `go_github_com__gin__gonic_gin`, and a path that is long or has other punctuation gets the end of the path and a hash.

A small program needs none of that. When it is one package that keeps to numbers, text, fixed arrays, structs, and lists and maps that it only reads or keeps in one variable, whose functions never call themselves and whose every print ends its line, you get `src/main.rs` and a short `Cargo.toml`, and nothing but Rust's own library. Such a program ends as Rust programs do: when it crashes, it exits with 101 instead of Go's 2 and prints Rust's message.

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
- When a test panics, the message leaves out Go's note `[recovered, repanicked]`.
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

A program crashes where Go's does, after the same output and deferred calls,
and ends with a failing exit status. Its crash report is plainer than Go's: it
gives the panic's message and the Go lines, and leaves out details such as
signal codes, addresses and panics that were recovered.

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

While a function's deferred calls run because it returns, its line in a stack
trace is that of its closing brace, where Go often gives the `return`'s.

When an assignment written over several lines panics, a stack trace can name
[a different line of it](https://github.com/tylerlaprade/go2rust/issues/759)
than Go's does. The panic and its message are the same.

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

While 16,384 goroutines have stacks, each more gets one of 256 MB, where Go's
can all grow to 1 GB. A program runs out of address space at [several hundred
thousand goroutines](https://github.com/tylerlaprade/go2rust/issues/765) with
stacks at once, where Go can run millions. Both limits are lower with a processor or a
`ulimit -v` that allows less address space. `debug.SetMaxStack` doesn't change them.

On Intel processors, a NaN from arithmetic whose values the Rust compiler
works out, such as `zero / zero`, can have the other sign than Go's.
`math.Signbit` and `math.Float64bits` show it; printing and comparing don't.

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

Windows support is experimental.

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

## What Works

go2rust translates Go's syntax, generics included, and the standard library packages that a program can import. The differences from Go that we know of are described [above](#the-translator-cmdgo2rust) and in the [open issues](https://github.com/tylerlaprade/go2rust/issues).

Four kinds of checks hold it to that:

- Every program in [`tests/`](tests/README.md) must print what Go prints for it.
- Go's own language tests run each day, and `tools/go_language_tests/known.tsv` lists the ones whose translations behave differently, with the reason.
- `tools/rules_std.sh` type-checks every importable standard library package for all six targets.
- The translator translates itself, and the result must write the same Rust.

To report a bug, open an issue or a pull request with the smallest Go program that shows it. [`tests/README.md`](tests/README.md) says how to add one as a test.
