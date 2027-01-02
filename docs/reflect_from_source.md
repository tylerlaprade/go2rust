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

**4b. Descriptors are abi data.** The translator's descriptors, and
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

## Step 5: translated packages

`internal/abi` (two intrinsics left as hooks) and `internal/reflectlite`
(seven hooks: `chanlen`, `maplen`, `unsafe_New`, `ifaceE2I`,
`typedmemmove`, `resolveNameOff`, `resolveTypeOff`) are translated from
source, December 2026. A map's object starts with its length and a
channel's with a function counting its queue, so `maplen` and `chanlen`
need no element types.

`reflect` and `iter` are translated from source too (December 12,
2026), over the hooks in `rt/src/native/reflect.rs` and
`rt/src/native/iter.rs`; the native reflect is gone.

- **Values.** `unsafe_New`, `typedmemmove`, `typedmemclr`, `growslice`
  and the rest work from a type's abi data alone, its size and pointer
  bytes, since the runtime's values are bytes laid out as Go lays them
  out and their zero values are zero bytes. They work for types reflect
  makes as well.
- **Maps and channels.** The map hooks call the map type's operations
  (`iface::Ops::Map`) with the map's handle; `internal/runtime/maps` is
  translated from its source, so the `Map` and `Iter` reflect ranges with
  are Go's own (docs/stdlib_boundary.md). A channel's object starts
  with its element type's operations (`chan::ChanOps`), so `chansend`,
  `chanrecv` and `rselect` need only the object, as gc's hchan knows its
  element type.
- **Calls** below.
- **Functions reflect makes.** `MakeFunc`'s `makeFuncImpl` and a method
  value's `methodValue` are objects whose first word is an assembly
  stub's address in gc. `FuncPCABI0` gives out the stubs' code words,
  and the runtime notes them; a call or a `Func` accessor that meets
  such an object uses a function value the runtime makes for it once,
  from the function type's operations, whose calls run the Go function
  with Values, as `callReflect` does, or the receiver's method, as
  `callMethod` does.
- **Types reflect makes.** The runtime's abi data lives in one arena
  (`abi::arena`), so abi data reflect made is told apart by a range
  check. The runtime makes a descriptor for one from its abi data
  (`abi::made_descriptor`): its name, kind and size, and no methods, so
  a type switch or an assertion does not match it; `==` calls the equal
  function reflect gave it, and hashing follows gc's typehash over the
  abi data. What needs a Rust type behind a made type panics, loudly: a
  map, a channel or a function value of a `MapOf`, `ChanOf` or `FuncOf`
  type, since the runtime's maps, channels and calls are Rust generics. `typelinks` gives reflect every
  type the runtime has described, sorted by string, so `SliceOf`,
  `MapOf` and the rest find the program's own types; a type the program
  has not described yet is not there, which gc's linker would have put
  there (so `reflect.MapOf(k, e) == reflect.TypeOf(map[K]E{})` can be
  false before the program has made a value of that map type).
- `PtrToThis` is an offset resolved when first asked for, so every
  type's pointer type is the program's `*T`, without making pointer
  types without end.

### Calls

amd64's `internal/abi` assigns arguments to registers (`IntArgRegs = 9`,
`FloatArgRegs = 15`). `reflect` lays a call's arguments out in
`abi.RegArgs` and a stack frame, by Go's register assignment, and hands
both to `call`.

- **`call`** reads the code word `f` points to. A function value's
  object keeps its signature's descriptor after the code word
  (`func::Obj`); a method's code word (`resolveTextOff`) is the runtime's
  entry of the method, which names its type, the interface convention's
  (`Ifn`, the receiver as one word) told apart from the method
  expression's (`Tfn`, the receiver as an argument of its type). The
  hook reads each argument from the registers and the frame by the
  assignment, boxes it, calls through the function type's operations,
  and writes the results back the same way.
- The assignment algorithm (the Go internal ABI specification,
  `reflect/abi.go`) is written once in the runtime, over descriptors
  (`rt/src/regabi.rs`).

### Order

1. 4a, function values one word.
2. 4b, abi descriptors, with the native reflect reading the new layout
   during the transition.
3. 4c, itab interfaces.
4. 5, one package at a time: `internal/abi`, then `internal/reflectlite`
   (`errors.As` and `sort.Slice` use it), then `reflect`. All three are
   translated from source (December 2026).
