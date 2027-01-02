# The memory model: from counted pointers to a garbage collector

A pointer in `rt/src/mem.rs` is one address, laid out as Go's is, so code
that copies a pointer's bytes or uses Go's field offsets reaches the right
memory. Boehm GC keeps the objects a program can reach alive
([the collector model](#the-collector-model)).

The rest of this document records the move to that model. Its measurements
and steps describe the runtime at each stage.

## Before the collector

A heap object in the first `rt/src/mem.rs` was an `Arc` around an
`UnsafeCell`. A pointer was a raw address plus a clone of the object's
`Arc`, which kept the object alive while the pointer existed:

| Go value | Rust value | Rust size | Go size |
| --- | --- | --- | --- |
| `*T`, `unsafe.Pointer` | `Ptr<T>`, `UPtr`: address and `Option<Arc<dyn Any>>` | 24 | 8 |
| `string` | `GoString`: address, length, `Option<Arc<[u8]>>` | 32 | 16 |
| `[]T` | `Slice<T>`: address, length, capacity, keeper | 40 | 24 |
| interface | `Iface`: descriptor and `Option<Arc<dyn Any>>` | 24 | 16 |

This works for ordinary Go. Reads clone a value out and writes replace
it. Copying a value clones its keepers, and that is why the output
calls `.clone()` on pointers, strings, slices and interfaces.

## What counted pointers could not do

**Go code that knows Go's layout.** go/types folds `unsafe.Sizeof`,
`Offsetof` and `Alignof` to gc's numbers. Code that adds those numbers
to an address finds the wrong bytes, because the Rust layout differs
wherever a struct holds a pointer, string, slice or interface.
`reflect` and `internal/abi` do this throughout. For example,
`FuncType.InSlice` finds the parameter types at
`unsafe.Sizeof(FuncType{})` past the type, and `Type.Uncommon` casts a
type to a larger struct.

**Go code that relies on a collector.** Go's own `unsafe` code copies
pointer-holding memory as bytes (`memmove`), round-trips pointers
through `uintptr`, and reads a map, channel or func value as one
`unsafe.Pointer` word. Under counted pointers, each of these copies a
keeper without counting it. The result is a double free or a
use-after-free, not a wrong answer.

So `reflect`, `internal/reflectlite` and `internal/abi` cannot be
translated from source on this model, and they stay hand-written in
`rt/src/native` (about 3,100 lines). User programs hit the same limits:

- `unsafe` pointer arithmetic over structs that hold pointers does not
  work;
- cyclic data is never freed: a doubly linked list built and dropped in
  a loop grows without bound;
- `runtime.SetFinalizer`, `weak` and `unique` cannot behave as in Go.

## The collector model

Go's model: thin pointers and a tracing garbage collector.

- `Ptr<T>` is a raw address, `*mut T`, and `Copy`. `UPtr` is `*mut u8`.
- `GoString` is `{ p, len }`, `Slice<T>` is `{ p, len, cap }`, and an
  interface is `{ tab, word }`. Each is `Copy`, and each is Go's size.
- A map, channel or func value is one pointer to a collected object.
- Every Go allocation, and every Rust allocation the runtime makes,
  comes from the collector's heap. The heap is scanned, so a Go pointer
  held in a `Vec` inside a channel's buffer keeps its object alive.
  Pointer-free data (`[]byte`, `[]float64`, string bytes) is allocated
  unscanned.
- The collector finds roots on the stacks of every goroutine's thread
  and in static data.

With layouts equal to gc's, `unsafe.Sizeof` describes the memory, and
Go's `unsafe` code works as written. With a collector, copying a
pointer's bytes is safe.

### Consequences for the output

Every Go value becomes a Rust `Copy` type. That includes structs and
arrays, because all their fields are. A Go assignment is a Rust
assignment, and the `.clone()` calls that only copied keepers leave the
output. This is the largest readability gain on the table.

### Consequences for the runtime

- Interfaces follow Go. An empty interface's first word is the type. A
  non-empty interface's first word is an itab: the interface type, the
  dynamic type, and the method table in the interface's order. A
  conversion between interface types, which is a no-op today, switches
  the first word. An interface method call indexes the itab instead of
  searching the type's methods by name.
- Type descriptors are laid out as `internal/abi` declares them
  (`abi.Type`, `UncommonType`, `Method`, `StructType` and the rest). The
  translator writes them as static data. The runtime's descriptor
  layer is what gc's linker would emit, and nothing more.
- `reflect`, `internal/reflectlite` and `internal/abi` are translated
  from source, over about 40 runtime hooks: `typedmemmove`,
  `mapaccess`, `chansend`, `resolveNameOff`, `call` and the others
  listed in `reflect/value.go`. `rt/src/native/reflect.rs` and
  `internal_reflectlite.rs` are deleted.
- Finalizers and weak pointers come from the collector.
- A value may sit at an address not aligned for its type, as Go allows
  on amd64: `unsafe.Slice((*uint64)(unsafe.Pointer(&b[3])), n)`, and
  crypto's XOR loops over bytes as words. A pointer's `load`, `store`,
  `with` and `with_mut`, and a slice's element reads and writes, `copy`
  and `append`, read and write such a value through a copy
  (`read_unaligned`); borrowing a slice's elements whole (`as_slice`,
  range over values) still needs them aligned.

### The collector

The collector is conservative: any word that looks like a pointer into
the heap keeps that object alive. Rust has no stack maps, so a precise
collector would need the generated code to register its roots. That
would put collector bookkeeping in every function of the output.

There are two ways to get a conservative collector:

- **Boehm GC (bdwgc).** A mature C collector, used by Crystal, GNU Guile
  and others. The `bdwgc-alloc` crate makes it Rust's global
  allocator. Goroutine threads register with it when they start.
- **A collector written in Rust**, in the style of TinyGo's
  conservative collector: size-class spans, a page map from address to
  object, mark from stacks and statics, and stop-the-world by signal.
  This is more code, and memory bugs in it are hard to find.

Open question for Tyler: is the runtime allowed to link a C library?

Which memory to scan comes from the types. `Zero::NO_POINTERS` says
whether a type holds no pointers: true for numbers, false for pointers,
strings, slices, maps, channels, functions and interfaces, an array's
from its element's, and a struct's from its fields', worked out at
compile time by `go_struct!` with one check for each field, so the
output carries nothing for it. A slice's backing array and a `new(T)`
of such a type come from the collector's unscanned (atomic) heap, as
gc's noscan objects do: the collector does not read them, and bytes or
numbers that happen to look like an address keep nothing alive.

## Order of work

Each step ends with every fixture passing and self-hosting identical.

1. **Prototype and measure.** Outside the repo, build an
   allocation-heavy benchmark (binary trees, map churn, string building,
   many threads) on the counted model and on the collector. Check thread
   registration with `std::thread` and with panics unwinding through
   collected frames. This step decides whether to go on.
   Done on Dec 12 2026 with the system's Boehm GC (libgc 8.2). The
   collected programs were written by hand in the shape the output would
   take, with thin `Copy` pointers and the collector as global allocator.
   All three versions print the same output.

   | Program | Go | Counted (today's output) | Collected |
   | --- | --- | --- | --- |
   | binary trees, depth 18 | 1.83 s, 45 MB | 5.44 s, 88 MB | 1.54 s, 66 MB |
   | the same on 8 goroutines | 1.52 s, 56 MB | 3.00 s, 101 MB | 1.28 s, 75 MB |
   | a doubly linked list built and dropped 300 times | 0.16 s, 9 MB | 0.50 s, 603 MB | 0.39 s, 9 MB |

   Objects held only in a `Vec`, a static, a boxed closure, a channel
   between goroutines, or a panic payload during unwinding all survived
   repeated collections. So did objects held only in a `thread_local!`
   of a spawned thread: glibc puts a thread's static TLS block inside its
   stack mapping, which Boehm scans. The process's first thread is the
   exception, because its TLS block is allocated apart from its stack.
   Objects held only in its thread-locals were freed. Go code already
   runs on spawned threads (`run_main`), and the first thread only joins.
   That thread's TLS block still has to be registered as a root, because
   std keeps allocations there. On macOS every thread's block is
   allocated apart from its stack, so each thread registers its own
   (`rt/src/platform.rs`).
   Allocations aligned past 16 bytes, such as `mpsc`'s cache-padded
   slots, need `GC_memalign`.
2. **Switch the runtime's memory, keeping its API.** Thin `Copy`
   representations behind today's methods, and the collector as the
   global allocator. The output does not change. `.clone()` on a `Copy`
   type still compiles. A test checks each runtime type's size against
   gc's.

   Done, with Boehm. `Ptr`, `UPtr`, `GoString` and `Slice` are Go's
   sizes. A map, channel, function value or interface holds its object
   through `Gc<T>`, a `Copy` address. An interface is still 24 bytes
   (Go's is 16) and a function value 16 (Go's is 8); step 4 makes them
   Go's. Goroutines run on threads made by `gc::spawn`, which registers
   each with its whole stack mapping before it runs any Rust. That
   covers its thread-local storage too. Timers name their object by a
   weak reference (`gc::Weak`). `runtime.GC`, `ReadMemStats`,
   `SetFinalizer` and `AddCleanup` work: an object's cleanups, kept by
   its base address (a cleanup's pointer may point into it), run from
   the collector's finalizer for the object, after a finalizer it has
   and once it is unreachable again, one after another on the finalizer
   goroutine. The collector is paced as Go's by GOGC: it
   does not collect before the heap reaches 4 MB times GOGC/100, and
   then lets the program allocate about GOGC percent of the live heap
   between collections; `debug.SetGCPercent` changes it, and GOGC=off
   or a negative percentage leaves only the collections asked for. Today's output on this runtime:

   | Program | Go | Counted | Thin and collected |
   | --- | --- | --- | --- |
   | binary trees | 1.83 s | 5.10 s | 1.67 s |
   | same, 8 goroutines | 1.52 s | 2.73 s | 1.39 s |
   | linked list churn | 0.16 s, 9 MB | 0.41 s, 601 MB | 0.13 s, 12 MB |
   | map and string churn | 0.27 s | 0.65 s | 0.35 s |

   Counted pointers on the collector, the intermediate state, were
   slower than either. Each free took the collector's lock, and binary
   trees on 8 goroutines took 11.6 s.
3. **Copy in the output.** The rules stop writing copies of values.

   Done. `GoType` requires `Copy`; generated structs and newtypes derive
   it. The output and the standard library's translation carry no
   `.clone()`: the self-translation's 410,000 lines had one, which is
   gone too. The realistic fixtures lost about 9% of their lines.
4. **Itab interfaces and abi-laid-out descriptors.**
5. **reflect, reflectlite and abi from source.** Delete the native
   modules. Update `docs/stdlib_boundary.md`. Done (December 2026):
   docs/reflect_from_source.md.

## What stays the same

- A program with a data race keeps it. Reads and writes through
  pointers remain unsynchronized, as in Go.
- This change left goroutine scheduling alone. A later one made goroutines
  coroutines on the runtime's worker threads ([goroutines.md](goroutines.md)).
- The rules do not change shape until step 3, and they change only
  where they wrote copies.
