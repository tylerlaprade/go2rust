# reflect from source

Status: design, December 2026. Steps 4 and 5 of
[memory_model.md](memory_model.md). It depends on that document's steps
1 to 3, which give Go's values Go's sizes and put them on a collected
heap.

`reflect`, `internal/reflectlite` and `internal/abi` are hand-written
today, in `rt/src/native` (about 3,100 lines). The goal is to translate
them from Go's source like any other package. What stays hand-written
is a small layer that gc's compiler, linker and runtime provide to them
in Go:

- **type descriptors**, laid out as `internal/abi` declares them;
- **about 40 runtime hooks**, the functions `reflect` declares without
  a body (`typedmemmove`, `mapaccess`, `chansend`, `resolveNameOff`,
  `call`, …);
- **the calling convention**, which `reflect` uses to call functions and
  methods and to make them (`Value.Call`, `MakeFunc`, method values).

## What reflect assumes about memory

The translated source must find the bytes it expects. After steps 1 to
3, it does for these:

- A pointer, `unsafe.Pointer`, map or channel value is one word.
- A string is `{data, len}` and a slice is `{data, len, cap}`.
- `unsafe.Sizeof` and `Offsetof` describe the memory, because the
  layouts are gc's.
- Copying pointer-holding memory as bytes is safe: the collector scans
  it.

These still differ:

- **A function value** is 16 bytes, a fat pointer to its closure. Go's
  is one word: a pointer to the closure object, whose first word is
  the code. `reflect` reads it as one word (`*(*unsafe.Pointer)(v.ptr)`)
  and passes it to `call`.
- **An interface** is 24 bytes: a descriptor and a fat pointer to the
  boxed value. Go's is two words. An empty interface holds
  `{*abi.Type, data}`, and a non-empty one holds `{*itab, data}`, where
  the itab holds the interface type, the dynamic type and the method
  table in the interface's order. `reflect` reads both forms
  (`emptyInterface`, `nonEmptyInterface`).
- **A descriptor** is the runtime's own struct (`rt/src/iface.rs`).
  `reflect` reads `abi.Type`, casts it to the kind's larger struct
  (`StructType`, `FuncType`, …), and finds the uncommon type, the
  methods and a function's parameter types at fixed offsets past it.

## Step 4: interfaces and descriptors as Go lays them out

**4a. Function values are one word.** A `Func` is a thin pointer to a
collected closure object. The object's first word is its code: a
pointer to a per-signature entry that `call` can use (see "Calls"). The
fat `Box<dyn Fn>` lives inside the object. Calls from generated code
stay `f.get()(args)`.

**4b. Descriptors are abi data.** The rule emitter's descriptors, and
the runtime's for its own types, are built as gc's linker would write
them:

- `abi.Type`, then the kind's fields, then `UncommonType` and the
  method array, in one allocation.
- The word before the `abi.Type` holds the address of the runtime's
  descriptor (zero value, copy, boxing, map and channel operations),
  where Go code never looks. The runtime finds it at a fixed negative
  offset (`AbiType::runtime`, and `Deref` to `Type`).
- `NameOff`, `TypeOff` and `TextOff` are indices into tables of the
  runtime. `resolveNameOff` and the others look them up. Names are
  encoded as `abi.Name` encodes them.
- Pointers, maps, channels, functions and `unsafe.Pointer` are marked
  `KindDirectIface`, as in gc: an interface's data word holds such a
  value itself, unboxed, and points to a box for every other type.
  reflect assumes it: `MakeMap`, `MakeChan` and `MakeFunc` return Values
  of these kinds without `flagIndir`, which `packEface` accepts only for
  a direct type. Boxing a pointer into an interface no longer
  allocates.

Done, December 2026 (`rt/src/abi.rs`). A descriptor makes its abi data
when first asked for it (`Type::abi`): a type's parts may point back to
it, so the data is built under a lock its thread may take again, and a
part being built further up the thread's stack lends its address. The
runtime's descriptors stay where they are, statics among them. An
interface's first word is the abi data (`Iface::t`).

**4c. Interfaces carry itabs.**

- `any` and the empty interface literal stay `Iface`, two words:
  descriptor and data.
- A non-empty interface type holds `{itab, data}`.
- A conversion between interface types switches the first word: to
  `any` it takes `itab.Type`, and to a non-empty interface it looks up
  or builds the itab, as `getitab` does. Today that conversion is a
  no-op.
- A method call through an interface indexes the itab
  (`itab.Fun[i]`), with `i` from the interface's sorted method set,
  instead of searching the type's methods by name. Method wrappers take
  the data word.
- Generic code reaches a value's dynamic type through `GoType`, which
  each interface type implements knowing its own form.

How, in order (December 2026):

1. **The itab** (`rt/src/abi.rs`): `ITab` laid out as `abi.ITab`,
   `{Inter, Type, Hash, Fun[n]}`, one per (interface type, dynamic type)
   pair, built when first needed and kept in a table, as `getitab` keeps
   its own. `Fun[i]` is the address of the dynamic type's `Method`
   entry for the interface's `i`th method in sorted order, the order
   `imethods` keeps. A type that lacks a method gets no itab.
2. **The value** (`rt/src/iface.rs`): a non-empty interface is a Rust
   type of its own, `Itab` interface `{tab, w}`, the same two words as
   gc's. Its dynamic type is `tab.Type`; to `any` is
   `Iface { t: tab.Type, w }`; from `any`, after an assertion checked
   the methods, it looks the itab up. ==, hashing and printing go
   through the `any` form. `go_interface!` declares a non-empty
   interface's newtype over it.
3. **The rules**: a non-empty interface type is a newtype of the itab
   form; conversions between interface types (4.6) switch the first
   word; a method call indexes the receiver's static interface type's
   itab, whatever interface declares the method (an embedded one's
   method is called through the embedding interface's itab); `error`
   is a non-empty interface like any other, in the runtime too.
   Conversions go through the `any` form (`x.to_any().to::<I>()`),
   which each interface type converts from knowing its own form, so
   the native `reflect.Type`, which keeps the `Iface` form until
   reflect is translated from source (step 5), meets the rest there.
4. Every fixture passing and self-hosting identical, and the abi data's
   `InterfaceType` and reflect's `nonEmptyInterface` reading the same
   words.

Each sub-step ends with every fixture passing and self-hosting
identical, as before.

## Step 5: the source tier

`internal/abi` (two intrinsics left as hooks) and `internal/reflectlite`
(seven hooks: `chanlen`, `maplen`, `unsafe_New`, `ifaceE2I`,
`typedmemmove`, `resolveNameOff`, `resolveTypeOff`) are translated from
source, December 2026. A map's object starts with its length and a
channel's with a function counting its queue, so `maplen` and `chanlen`
need no element types.

`reflect` remains native. Translating it (tried, December 2026) first
needs `internal/runtime/maps`' `Map` and `Iter` in the runtime, and then
about 45 hooks. Three of them need more than the runtime has:

- **Types reflect makes.** `StructOf`, `ArrayOf`, `SliceOf`, `MapOf`,
  `ChanOf`, `FuncOf` and `PointerTo` of a new type write abi data that
  no runtime descriptor stands behind, so the runtime cannot zero, copy,
  box or compare their values the way it does a translated type's. gc's
  runtime works from abi data alone (size, pointer bitmap, `Equal`,
  `Hasher`); the hooks would have to as well, and a map or channel of
  such a type needs a map and a channel that are not Rust generics.
- **`call`**, the calling convention below.
- **`MakeFunc`.** A function value it makes is a raw object whose first
  word is `makeFuncStub`'s address and which has no Rust closure behind
  it, so the runtime's `Func` has to recognize that code word and call
  through `callReflect`.

The native module has none of the first (it panics on them), and does
the other two through its own descriptors' operations.


- `internal/abi`, `internal/reflectlite` and `reflect` leave
  `NativePackage` (`rules/decl.go`) and become source with hooks in
  `docs/stdlib_boundary.md`.
- `internal/runtime/maps` stays native. `reflect` uses its `Iter`
  through `mapiterinit` and `mapiternext`, which the runtime provides
  over its own maps.
- The hooks are implemented in `rt/src/native/reflect_hooks.rs` over
  the step 4 descriptors and the runtime's maps, channels and
  functions.
- `rt/src/native/reflect.rs` and `internal_reflectlite.rs` are deleted.

### Calls

amd64's `internal/abi` assigns arguments to registers (`IntArgRegs = 9`,
`FloatArgRegs = 15`). `reflect` lays a call's arguments out in
`abi.RegArgs` and a stack frame, by Go's register assignment, and hands
both to `call`.

- **`call`** reads the function value's first word, a per-signature
  entry made when the function value was. The entry decodes the
  arguments from registers and frame by the same assignment, calls the
  Rust function, and encodes the results back.
- **`MakeFunc` and method values** run the other way. `makeFuncStub`
  and `methodValueCall` are assembly in Go. Here, `MakeFunc`'s function
  object is one whose entry encodes its Rust arguments into a frame and
  calls reflect's `callReflect`.
- The assignment algorithm (the Go internal ABI specification,
  `reflect/abi.go`) is written once in the runtime, over descriptors.

### Order

1. 4a, function values one word.
2. 4b, abi descriptors, with the native reflect reading the new layout
   during the transition.
3. 4c, itab interfaces.
4. 5, one package at a time: `internal/abi`, then `internal/reflectlite`
   (`errors.As` and `sort.Slice` use it), then `reflect`.
