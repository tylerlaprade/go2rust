# Translation rules

This is the specification the emitter follows: one rule for each Go construct. Each rule says what the construct becomes in Rust. It may depend on the construct's own types, from `go/types`, and on its own operands. It never depends on what surrounds the construct: whether it sits inside a call, an assignment, a closure or a goroutine. A program is translated by applying these rules to its syntax tree, and the result is right because each piece is right on its own.

Two things make that possible, and they come first: every Go value has one Rust shape, and reading or writing shared state is a single call that holds nothing afterward. With those, the rules below compose, and no combination needs a rule of its own.

If a program fails, the fix is to one of these rules, or to a shape. A fix that checks what surrounds a construct is not allowed (see AGENTS.md, "One local rule per construct").

The output is meant to be read and maintained by people (AGENTS.md, "The output is for people"): it keeps the program's packages, files, types, functions, names, comments and control flow.

## 0. What a rule may see

A rule sees its own node and a fixed list of facts, each computed once, before any Rust is written, by a named analysis:

1. **The type checker's facts about the node**: its type, an implicit conversion to an interface, the field or method a selector picks, a constant's value (`go/types`).
2. **Each variable's shape** (1.2): plain or shared, decided at its declaration; and whether a statement assigns it, whole or in part, after its declaration.
3. **The enclosing function's facts**: its signature and named results, and whether it uses `defer`, `goto` or `return` (a range over a function's body included, whose returns are its function's).
4. **Branch targets**: which loop, `switch` or `select` a `break` or `continue` leaves, which label a `goto` names, and the Rust labels they use. A statement list that holds a `goto`'s label is one more target: the loop that runs it (3.10) has a label, which the labeled statement carries.

The rules see the program after two Go-to-Go steps. `prints` (5) replaces `fmt` with the runtime's printer in a package whose prints the Go types settle. `order` (1.4) moves the operations that gc runs before Rust would into variables. Neither adds a fact.

Nothing else. No rule asks whether it is inside a closure, a call, an assignment, a goroutine or a loop, or what its siblings are. The emitter's tests enforce this: they fail when the emitter gains state, when the facts gain a kind, or when a rule function takes a flag or a parent. Those failures are design failures. They are fixed by changing a shape or a rule in this file, not by updating the tests; a new kind of fact needs Tyler's agreement first.

## 1. Shapes

### 1.1 Types

Every Go type has one Rust type, and every one is `Copy`: a Go copy is a Rust copy. A pointer, string, slice, map, channel, function value or interface is an address the runtime's collector keeps alive (docs/memory_model.md), so copying one copies the address, as in Go.

| Go | Rust | Notes |
| --- | --- | --- |
| `bool` | `bool` | |
| `int`, `int8` … `int64` | `isize`, `i8` … `i64` | `int` is the machine word, as `isize` is; `int64` is `i64`, so the two stay different types in interfaces and type switches. |
| `uint`, `uint8` … `uint64`, `uintptr` | `usize`, `u8` … `u64`, `gort::Uintptr` | `gort::Uintptr` is a newtype over `usize`, as a defined type is, so an interface, a type switch and reflect tell it from `uint`. |
| `float32`, `float64` | `f32`, `f64` | |
| `complex64`, `complex128` | `Complex64`, `Complex128` | Runtime types with Go's arithmetic. |
| `string` | `GoString` | Immutable bytes, any bytes (not only UTF-8); cloning shares them. |
| `[N]T` | `[T; N]` | A value: assigning copies it. |
| `[]T` | `gort::Slice<T>` | A handle: backing array, offset, length, capacity. Copies share the array. |
| `map[K]V` | `gort::Map<K, V>` | A handle; copies share the map. nil is a handle to no map. |
| `*T` | `Ptr<T>` | One pointer type for every pointee: a variable, a field, an element (1.3). |
| `chan T`, `<-chan T`, `chan<- T` | `Chan<T>`, `RecvChan<T>`, `SendChan<T>` | A handle. A direction makes a type of its own (`Chan<T, RECV>`), as in Go, so `%T`, reflect, type switches and assertions tell them apart; a channel assigned or converted to one direction is the same channel, `c.recv_only()` or `c.send_only()`. |
| `func(A, B) R` | `gort::Func<dyn Fn(A, B) -> R>` | A shared closure; nil is no closure. A variadic `...T` parameter is `Variadic<T>` (4.5). |
| `struct{}` | `Empty` | Takes no space. Rust's `()` is what a function without results returns, so `func() struct{}` and `func()` stay two types. Where the package has an `Empty` of its own, `gort::Empty`. |
| `struct{…}` | `Struct_a_b_<hash>_<A, B>` | One generic Rust struct per shape (field names, tags, embedding, the package of unexported fields), declared once in a program, so that packages which write the same type mean the same type: in the package whose unexported names it has; if it has none, in the package that imports those of all its embedded types, when that one uses it; otherwise in a small crate of its own, `go_shape_<hash>`. A crate imports in its root the shapes it takes from others; its fields' types are its type arguments, so `struct{a T}` in a generic function is `struct{a int}` when `T` is `int`. An embedded field of a type the crate root can name keeps that type, which is part of the shape, and the struct has the methods it promotes, for interfaces; a method promoted through an embedded type declared in a function or mentioning a type parameter has no rule yet. `PartialEq` and `Hash` when Go can compare it; the runtime makes its name, size and equality from the instance's fields (`describe_struct`). |
| a named type `T` of a struct | `pub struct T { … }` | A generic struct whose fields do not use all its type parameters has one more field, `_types_: PhantomData<fn() -> (T,)>`, which takes no space. |
| a named type `T` of a non-struct | `pub struct T(pub U)` | A newtype, so `T` can have methods of its own. |
| a named type `T` of one of the runtime's structs, `type T atomic.Bool` | `pub struct T(pub atomic::Bool)` | A newtype, since the runtime's struct may have a field Go's does not. `x.F` is `x.0.F`. |
| a named interface type `I` | `pub struct I(pub NonEmpty)`, or `pub struct I(pub Iface)` without methods | A newtype of its values' form, as every named type is a newtype, so that `I` is a type of its own in `%T`, reflect and type switches (`*error`, `[]io.Reader`, `reflect.TypeFor[I]()`). See 4.6. |
| `any`, `interface{}` | `Iface` | The boxed value with its Go type descriptor. |
| `interface{ M(A) R }` | `Iface_M_<hash>_<A, R>` | A newtype of `NonEmpty` per shape (methods' names, how many parameters and results each has, variadic or not), declared where `struct{…}` is; its methods' parameters' and results' types are its type arguments, so `interface{ Get() T }` in a generic function is `interface{ Get() int }` when `T` is `int` (4.6). |
| type parameter `T` | a Rust type parameter | Bounds from the constraint (see 4.8). |

A function with several results returns a tuple.

### 1.2 Variables

Each variable's shape is decided once, at its declaration, from the function it is declared in (`facts.unwrapPlainVariables` turns this on; with it off, every variable is shared, which is how the rules were first made correct):

- **Shared**, if its address is taken (`&x`, slicing an array `x[:]`, or a pointer-method call on `x`), or a closure captures it and the closure or the function assigns it after the capture (a `return` with values assigns the named results). It is declared as `let x = Ptr::new(v);`, a variable of its own on the heap, and every use is a call: `x.load()` reads a copy, `x.store(v)` writes. `&x` is then `x`.
- **Plain** otherwise: `let x: T = v;`, or `let mut x: T = v;` when it is assigned again, and every use is `x`; a runtime method that only borrows its receiver borrows `x` where it is (`m.insert(k, v)`, `s.append(&[v])`, `ch.send(v)`), and so do comparisons, select's channels and a field of `x`, since no expression assigns it. A field or element of it is a path from it, `x.f = v`, with no pointer at the root (2). A closure that captures it moves in its own copy where the closure is made, as Go's would see it: nothing assigns it afterwards.
- **Plain and larger than 128 KB**, which Go keeps on the heap too (parameters and results excepted; a type parameter counts as one word): `let x: Box<T> = Zero::zero();`, with `mut` in the same way. The variable alone owns its memory. Its fields and elements read as a plain variable's do, `x[i] = v`, and the whole value is `*x`. One that a closure captures is shared instead, so that making the closure doesn't copy it.

A use never decides the shape; it only follows it. Package variables are always shared: other packages and goroutines reach them. One is a static, `pub static size: Global<isize> = Global::new();`, and a `Global<T>` stands for its `Ptr<T>`: `size.load()` reads it, `size.store(v)` writes it, `get!(root.left)` reads a field of it, and `*size` is `&size`. Parameters and results follow the same rule as locals, with a shared parameter copied into a cell at the top of the function.

After this analysis, a `Ptr` in the output marks exactly the state Go shares, which is what a person refactoring the Rust needs to see.

### 1.3 Memory

Go memory is memory: a `Ptr<T>` is an address in it, as a Go pointer is, and nothing more. Copying a pointer copies the address. The collector keeps an object alive while a pointer into it can be reached ([memory_model.md](memory_model.md)).

A variable, a field, a slice's backing array and a pointee are reached by loads and stores through that address, the way Go reaches them:

- `p.load()` reads a copy of the value and `p.store(v)` writes an already-computed value. The macros `get!(p.f)` and `set!(p.f = v)` read and write just the field at its own address, even when the pointer is unaligned.
- `addr!(p.f)` points to field `f` of `*p`, and `addr!(s[i])` to element `i` of a slice.
- Nothing is locked, so nothing is held after a call returns, and no rule has to know what else in a statement touches the same variable. A Go program with a data race stays racy in Rust, as it is in Go.
- `unsafe.Pointer`, `uintptr` conversions, atomics and system calls work on these addresses as they do in Go, so standard library code that relies on them (`math.Float64bits`, `strings.Builder`, `sync/atomic`) translates from source.

The unsafe code lives in the runtime, behind these calls. The generated program has none, except where the Go program uses package `unsafe`.

### 1.4 Evaluation order

Go evaluates calls, method calls and receives left to right. Rust evaluates a call's arguments, an operator's operands and a struct literal's fields left to right too, so writing operands in Go's order gives Go's order of calls.

The specification leaves open when a statement's other operands are read relative to those calls, and what a statement has done when an operand panics. gc has an answer for each. The translation gives the same one where a program that doesn't panic can print the difference, and where a call could be seen to run or not before a panic. Which of two panics comes first is not copied. gc works in three passes over a statement (`cmd/compile/internal/walk` and `ssagen`): it evaluates the *early* operations into temporaries, inner first, left to right; then its *middle* ones, the operands of the runtime calls the statement makes; then the *late* ones, left to right. In `fmt.Println(x, f())` it calls `f`, then reads `x`; Rust reads `x` first. In `fmt.Println(s[i], len(s[1:]))` it slices, then indexes, so an empty `s` panics with the slice's message.

- **Early:** calls; receives; `append`, `copy`, `len`, `cap`, `min`, `max`, `real`, `imag`, `complex`, `make`, `new` and `unsafe`'s functions; `&&` and `||`, whole; slicing; a type assertion to a type that is not pointer-shaped; a map literal; `[]byte(s)` and `[]rune(s)`; an operand that is not addressable converted to an interface whose dynamic type gc takes by address (`bool`, `int8`, `complex64`, a struct of several fields: `dataWordFuncName` in gc's `walk/convert.go`); and a map index's key that is not a variable, when the map's runtime calls take keys by address, as they do for every key type but strings and integers and pointers of 4 or 8 bytes (`mapKeyTemp` in `walk/order.go`).
- **Middle:** the operands of string concatenation and comparison and of conversions to a string; an operand converted to an interface; the values of a struct, array or slice literal, one whole value after another; a variadic call's packed arguments.
- **Late:** everything else: variables, fields, indexes, map lookups, dereferences, arithmetic, comparisons, conversions.

Each statement puts these together in its own way:

| Statement or operation | gc's order |
| --- | --- |
| `place = v` | early operations of both; the operands of `place` that are not a path of variables, fields and elements; `v`; the rest of `place`; the store |
| `m[k] = v` | `v`, then `m` and `k` |
| `x op= v` | the operands of `x`, `v`, `x`, the store; for a map, `v` first unless the operator divides |
| `a, b = x, y` and `return x, y` | early operations; the operands an earlier store could change (`ascompatee` in `walk/assign.go`); then one assignment after another, so a panic in the second leaves the first made |
| `f(x, y)` | the receiver, the arguments, the function value, then its nil check |
| `append(s, x)` | `x`, then `s` |
| `s[lo:hi]` | the bounds, then `s` |
| `x == y` of interfaces | `y`, then `x` |
| `p.a[i]`, `a` an array | the nil check of `p`, then `i` |
| `map[K]V{k: v}` | each entry as `m[k] = v` |
| `c <- v` | `v`, then `c`, unless `v` is addressable |
| `go f(x)`, `defer f(x)` | `f`, then `x`, as a parallel assignment to temporaries |
| `select` | every case's channel and value, in order |
| `var x = T{a, b}` in a package | each element as a statement of its own |

The package `order` makes this order explicit in the Go before the rules run, so that each rule still writes its operands left to right. It lists a statement's steps in gc's order, each with when Rust would run it and what can be seen of it: an effect, a read of what an effect can change, a panic. A step becomes a variable declared just before the statement when Rust would run it after a step it can be told from, or when such a step has moved. Two panics move nothing. Each variable is named after the function it calls or what it reads:

```go
fmt.Println(s[0], len(s), set())   →   len1 := len(s)
                                       set1 := set()
                                       fmt.Println(s[0], len1, set1)
```

The pass covers every statement and the values of package variables:

- An `if`'s condition and a `switch`'s tag move into a block with the statement's init, and a `for`'s post statement into a block of its own.
- The right operand of a `&&` or `||` whose steps move is computed in an `if`.
- A map literal whose steps move is filled one entry at a time.
- A `switch` whose cases' steps move finds the number of its case first, then switches on that.
- A parallel assignment whose stores would come too early or too late becomes the assignments gc makes.
- A package variable's value whose steps move is computed by a function literal.

Two orders are not gc's: the operands of a statement whose label a `goto` names and which a `break` may also name, or which declares variables, are not rewritten; and a function that gc inlines into a package variable's value, `var x = f()` with `func f() []int { return []int{a, g()} }`, reads `a` after `g` as it does with inlining off (`-gcflags=-l`).

## 2. Places

A place is something Go can assign to or take the address of. Places are built from a root and a chain of projections:

| Go | Root or projection |
| --- | --- |
| `x` (plain) | root: the Rust variable |
| `x` (shared) | root: the cell |
| `*p` | root: the pointer's target |
| `s[i]` (slice) | the path to `s`, then `[i]`: element `i` of `s`'s array, bounds-checked as Go does |
| `m[k]` (map), `s[i]` (string) | the same, at the end of a path that is read, or for a map stored to |
| `a[i]` (array) | projection of `a`'s place; `i` is evaluated with the place's operands and checked when the place is read or written, so `*p, a[i] = x, y` sets `*p` before an out-of-range `i` panics, as Go does |
| `v.f` | projection of `v`'s place (through embedded fields as `go/types`' selection says) |
| `p.f` with `p` a pointer | the path to `p`, then `.f` |

Three operations use a place, each with one rule:

- **Read** with `get!(path)`, or just `x.path` for a plain root.
- **Write** with `set!(path = value)`, or `x.path = value` for a plain root. The macro evaluates the value, then follows the path, then stores.
- **Address** (`&place`) gives the shared variable's own `Ptr`, or `addr!(path)`.

The path is the one Go writes: `p.next.next.val` is `get!(p.next.next.val)`, and `l.rows[i].cells[j] = v` is `set!(l.rows[i].cells[j] = v)`. A map's element that is a pointer is on the path too, read once: `m[k].val` is `get!(m[k].val)`. An element of a named type's value is `get!(x.0[i])`. The macros follow it from left to right. Before a field they check that the pointer to it isn't nil; at an index they evaluate the index, then read the slice, map or string header and check the bounds. They form raw pointers and never borrow the enclosing value. A root that isn't a name, or a name after its package's (`get!(store::Default.Size)`), goes in parentheses, as in `get!((f()).x)`.

A newtype projects its contents through `.0`. A generic array uses `gort::GoArray::elem_ptr(p, i)`. For a union of sequences, `GoSeq::save` takes the slice header or array pointer when the operands are evaluated. For an inline array it saves nothing. `GoSeq::element` uses the saved handle or resolves the array's location at the read, write or address operation. For example, in `x, x[i] = y, v`, an array stores `v` in the new contents of `x`, while a slice or pointer stores through the old handle.

The index runs once. The bounds check stays at the access, after any earlier stores and after the nil check on an array pointer. The resulting pointer starts a new projection for any remaining fields or indices. A plain local supplies a raw address, read-only for a read and mutable for a write. Taking an address that can point into a local array makes the variable shared (1.2). Unaligned reads and writes copy only the selected value.

## 3. Statements

A statement that needs several Rust ones, such as `a.x, b.y = f()` with its `let (v1, v2) = f();`, writes them one after another in the block it is in. The temporaries it declares have names that nothing else in the function has, so they can't hide a Go variable. A block of its own stands only where Go has a scope: `{ … }` itself, and an `if`, `for` or `switch` whose init declares a variable.

### 3.1 Declarations

- `var x T` → `let x = T::zero();` for a named type, `let x: isize = 0;` and `let x: Ptr<T> = nil();` for others, `let mut x` when `x` is assigned later (1.2), or `let x: Ptr<T> = Ptr::new_zero();` (1.2), which makes a type whose zero is all zero bytes (an array of numbers) zeroed on the heap, as Go makes a large variable, not on the stack first. A package variable and `new(T)` are made so too.
- `x := e` → `let x = e;`, `let mut x` likewise, or `let x = Ptr::new(e);`. The `let` gives the type, `let x: T = e;`, where `e` doesn't: a number, a text, nil, a function, a list, a map, `make`, a literal of a generic type, a call of a generic function.
- `const N = 10` → `const N: i64 = 10;` keeping the name; uses refer to `N`. `go/types` gives each constant's value and type. An untyped constant used as another type is written as a literal of that type.
- `type T …` → a struct, newtype or alias (1.1), with the type's doc comment. Each defined type has one `go_metadata!` invocation with its fields and methods. The macro checks the fields against the Rust declaration and builds the type descriptor and method wrappers. The emitter puts a package's invocations in a file of their own, `types.rs`, in declaration order. For a local type the invocation is at the end of the block that declares it. An alias keeps the type parameters its type mentions: `type Second[A, B any] = []B` is `type Second<B> = Slice<B>;`, since Rust refuses one that is unused. A use of an alias is written as the type it stands for, so none passes an argument for a parameter left out.
- `iota`: the constant's value from `go/types`, keeping the declaration's names.
- A package variable with `//go:embed patterns` is filled in as gc fills it in. The translator copies the files the patterns name (a directory standing for the files under it but those whose names start with `.` or `_`, unless `all:`) into the crate under `embed/`, and writes in the directive's place `//go2rust:embed` with their names, an `embed.FS`'s entries with each directory too, in the order `embed.FS` keeps them. The variable is then `GoString::lit_bytes(include_bytes!("embed/f"))`, `gort::Slice::from(include_bytes!("embed/f").to_vec())`, or an `embed::FS` of those entries.

### 3.2 Expression statements, `++`, `--`

- `f(x)` → `f(x);`
- `x++` → `x op= 1` (3.3), `x--` likewise.

### 3.3 Assignment

- `place = e`: the write rule.
- `place op= e`: `set!(path op= e)`, or `x.path op= e` for a plain root, when Rust has the operator with Go's meaning, as it does for `+ - * & | ^` of numbers. The macro follows the path once, reads, evaluates `e`, then stores. For the other operators and types it is the write rule with the value `read op e`, and the order pass first puts a call in the place's operands into a variable, so it runs once. A map's entry is `m.update(k, |old| old op e)`.
- `a, b = e1, e2`: `(a, b) = (e1, e2);` for plain variables. For other places, `let (v1, v2) = (e1, e2);`, then the write rule for each place in turn. This is Go's two-phase rule, and it is what makes `a, b = b, a` swap. A place's operand that mentions a variable the same assignment assigns (the `cur` of `prev, cur, cur.next = cur, cur.next, prev`) is read into a variable first by the order pass, after the statement's early operations, so the place a rule writes reads only what no store of the statement changes. gc puts a map entry in the map before the late operands of its value, so in `m[k], x = p.n, 9` a nil `p` panics with the key already there: when such a value can panic, the pass writes `let e = m.entry(k)`, which finds or adds the entry, and stores through `e`.
- `a, b = f()`: `let (t1, t2) = f();` then write each.
- `v, ok = m[k]`, `v, ok = x.(T)`, `v, ok = <-ch`: the comma-ok form of the expression (4.3, 4.6, 4.10) returns a tuple.
- `_ = e`: `let _ = e;`. Where `e` is read through a pointer, as in `_ = *p`, `_ = p.f` and `_ = p.a[i]`, Go reads one byte at `p` itself, never the field or the element, and then checks the index. So each is `p.probe();`, and the last is followed by `let _ = go_index(i, n);`.

### 3.4 `if`

`if init; cond { … } else { … }` → `{ init; if cond { … } else { … } }`, the outer block only when `init` declares a variable.

### 3.5 `for`

- `for cond { … }` → `while cond { … }`.
- `for { … }` → `loop { … }`.
- `for init; cond; post { body }` → `{ init; while cond { body; post } }`, the outer block only when `init` declares a variable, with `continue` written as `post; continue` when `post` is `i++`, `i--` or `i += c` for a constant `c`, `i` is a plain variable, and no other variable hides it at the `continue`. If any `continue` of the loop can't be written so, all of them jump to `post`: the body is a labeled block, `'body: { … }`, and `continue` is `break 'body`.
- A condition with calls gc makes before its other operands (1.4) is evaluated each time at the start of the body, which breaks when it is false: the order pass writes `for init; ; post { ops; if !(cond) { break }; body }`.
- Since Go 1.22 each iteration has its own loop variable. A plain loop variable already behaves that way. A shared one is copied into a fresh `Ptr` before `post`, which changes the copy.
- In a file on an older Go version, the iterations share one variable, so a shared one is not copied. The file's version is its module's `go` line, or 1.16 when the module has none, unless the file's own `//go:build` line names one.
- The body is a block of its own when it declares a name that hides a local variable around it (`i := i`), so that the copy and `post` use the loop's.

### 3.6 `range`

The range expression is evaluated once, as Go does.

| Go | Rust |
| --- | --- |
| `for i, v := range s` (slice) | `for (i, v) in s.range()`: length fixed at the start, `v` a copy of each element as it is reached |
| `for i, v := range a` (array) | over a copy of the array, as Go copies it |
| `for i := range a` (array, or a pointer to one) | over the length, `for i in 0..4isize`: Go evaluates `a` only when it has a call or a receive in it |
| `for i, x[i] = range s` (assigning places it has) | assigns as `i, x[i] = k, v` would, in parallel: the order pass rewrites it to `for k1, v1 := range s { i, x[i] = k1, v1; … }` when the value's place reads the key's variable. Over a function, gc assigns the key, then the value, and so does this |
| `for i, r := range str` | `for (i, r) in str.runes()`: byte offsets, U+FFFD for invalid bytes |
| `for k, v := range m` | `for (k, v) in m.range()`: Go's rules for entries added or deleted while ranging |
| `for v := range ch` | `while let Some(v) = ch.recv_until_closed()` |
| `for i := range n` | `for i in 0..n` |
| `for x := range seq` (a function) | `gort::Func::get(&seq)(gort::Func::from(move |x| -> bool { range_state.enter(); body; range_state.next() }))` with the loop body as the yield function |

The loop variables follow 1.2 and 3.5. In a file on a Go version before 1.22, a shared one is declared once before the loop, and each iteration stores into it: `let x1 = s; let v: Ptr<isize> = Ptr::new_zero(); for (_, v2) in x1.range() { v.store(v2); … }`. The range expression is evaluated before the declaration, since it may name a variable that the loop's own hides. A range that assigns to places it already has, `for i, x[f()] = range y`, is a range that defines new variables and assigns them to the places at the start of its body, as a statement of its own (3.3). Over a function, gc assigns the key and then the value, in two statements, before the body checks its `range_state`.

The body of a range over a function is a closure, so it cannot leave the code around the loop itself. `range_state`, a `gort::RangeState` each such loop declares, is where the loop stands. The body calls `enter` first, which panics with Go's runtime error when the iterator may not call it: after the body stopped the loop, after a panic in the body, or after the loop ended. A `continue` of the range returns `range_state.next()`, which is true; anything else that ends the loop returns `range_state.stop()`, which is false, and `range_state.end()` after the iterator returns panics when it recovered a panic of the body. A loop whose body leaves more than itself writes how in `range_exit`, a `Ptr<&str>` the outermost such range in a function declares: `"break"`, `"return"` (with the values in the function's result variables, stored at the `return`, so the iterator reads and changes them as Go's does; when the results have no names and the function no `defer`, the outermost range declares the variables), or a `break` or `continue` of an outer loop as Rust writes it (`"continue 'outer"`), or a `goto` of a label outside the body (`"goto again"`). After the iterator returns, a `match` on `range_exit` acts on it: it jumps to the loops around the range or to the label (3.10), or returns; in a range inside another's body, what it cannot act on it hands on by returning `false` in turn. A `defer` in the body defers to the function: it pushes onto a `RangeDefers` list, whose calls move to the function's `defers` when the range ends, also by a panic.

### 3.7 `switch`

- An expression switch evaluates its tag once: `let tag = e;`. Without `fallthrough` it becomes `if tag == a || tag == b { … } else if … else { default }`. Cases are tested in order, the default last, as Go does.
- A switch on an integer whose cases are all constants, without `fallthrough`, is a `match`: `match e { b'+' | Stop => { … } _ => { default } }`, and `_ => {}` when Go has no default. An arm that only returns is `b'+' => return l + r,`, or `b'+' => l + r,` where the switch ends the function. The tag's type is a Rust integer, not a named type or `uintptr`, and a rune's character is a cast, which can't be a pattern, so a switch with one keeps the `if` form. Rust takes a name it can't find for a pattern that matches anything, so translated crates refuse a pattern that nothing can reach.
- A condition, case or range that shows a struct literal has parentheses around it, `if (p == T { … }) {`, because Rust reads the `{` of a bare one there as the start of the block. Go's own parentheses around a whole condition go only when it shows none.
- With `fallthrough`, the clause is chosen first, by its place (the default's when no case matches): `let mut case = if tag == a { 1 } else if … else { n };`. The bodies follow in source order, each run when it is the chosen one, `if case == 1 { … }`, and a body that ends in `fallthrough` chooses the next: `case = 2; // fallthrough`.
- `break` inside a switch leaves the switch: the switch is a labeled block, `'sw: { … }`, and `break` is `break 'sw`.

### 3.8 Type switch

`switch v := x.(type) { case A: … case B, C: … case nil: … default: … }` → a chain of `if let (v, true) = x.assert_ok::<A>() { … } else if x.is::<B>() || x.is::<C>() { … }`, after `let x = e;` when `e` is more than a name. A case that doesn't use `v`, or whose `v` is a variable on the heap, tests `x.is::<A>()`. In a case with several types, or the default, `v` is `x` itself. `case nil` tests `x == nil()`.

### 3.9 `select`

`select { case v := <-c1: … case c2 <- e: … default: … }` → evaluate every channel and every value to send, in source order, then `match select(&[c1.recv_case(), c2.send_case(e)], has_default) { (0, v) => …, (1, _) => …, _ => default }`. The runtime chooses uniformly among ready cases, as Go does. A case that assigns, `case v, ok = <-c:`, is an assignment (3.3) in its arm: the places' operands, then the stores.

### 3.10 `break`, `continue`, labels, `goto`

- `break` and `continue` → the same; a Go label `L:` on a loop → a Rust label `'L:` (`'loop_:` for a label that is a Rust keyword).
- `goto`: a statement with two labels, `A: B: s`, is first written `A: ; B: s`. A statement list (a block or a case's body) that holds a label some `goto` jumps to is split at those labels into parts, run by `let mut goto_1_ = ""; 'goto_1: loop { match goto_1_ { "" => { … goto_1_ = "L"; } "L" => { … break 'goto_1; } } }`. `goto L` → `{ goto_1_ = "L"; continue 'goto_1; }`, from anywhere inside the list. Go forbids jumping into a block or over a declaration, so this covers every `goto`. The variables the list declares are declared before the loop, so every part sees them, and one that hides a variable around the list is `x__`, since statements before its declaration still name the other. A declaration in a part assigns: `x := f()` is `x = f();`, `var x int` is `x = 0;`, and a shared variable is a new one each time it is declared, `x = Ptr::new_zero(); x.store(f());`. A `break` or `continue` of a loop around the list names the loop's label, since the `goto` loop sits between them.

### 3.11 `return`

- `return e1, e2` → `return (e1, e2);`. Where nothing of the function follows it, the value alone, `(e1, e2)`, through the blocks, `if`s and `match`es that end the function. The body of a range over a function keeps `return`, and so does a block that declares a type.
- With named results, `return` alone returns the current values of the result variables, and `return e1, e2` assigns them first. Results are variables under 1.2, so a deferred closure that changes one changes what the caller gets.
- A function with results ends where its last statement leaves it, as Go requires. Rust sees the same but after a `fallthrough` or in a function with a `goto`, whose Rust ends in `unreachable!("go2rust: missing return")`.

### 3.12 `defer`, `panic`, `recover`

- A function with a `defer` runs its body inside `defer_scope(|defers| { … })`.
- `defer f(a, b)` evaluates `f`, `a` and `b` now and adds the call to `defers`: `defers.push("pkg.f", move || { f(a, b); })`. It names the function it calls, by its full name (package main is `main`; a function literal has the name of the function around it and gc's number for it, `"(*main.Ledger).Post.func1"`). `defer x.M(a)` binds the receiver now, as the method value `x.M` would (`let r = x;`), and the deferred call is `T::M(r, a)`. `defer func() { … }()` binds the literal's captured variables now, and its body is the deferred call's. A func value names the function its calls reach first, which only the value knows, so its call is `defers.push_any(move || { gort::panic::deferred_func(&f); … })`. A `Func` made from a named function or from a literal that does not say `recover` reaches its own code, named by the Rust type of the function or closure; a method value (`gort::Func::method`), and a literal that says `recover` (`gort::Func::recovering`), reach whichever function first checks, which is the method, or the literal itself. A deferred call of an interface's method names the method of the value's type the same way (`gort::panic::deferred_method`), and one of a builtin names nothing.
- `defer_scope` runs the deferred calls when the body returns, last-in first-out. A deferred call that panics there starts a panic that runs the rest of them. A `return` in a function with a `defer` is a plain `return`; the scope runs the deferred calls.
- `panic(v)` → `panic(v)`, which boxes `v` in an `any` itself; `panic(nil)` is `panic(Iface::zero())`. As in Go, it runs the goroutine's deferred calls on top of the stack that panicked, innermost function first, so a trace taken in one shows where the panic began, and memory only that stack holds stays alive. Once a deferred call has recovered, the stack is cut back to that call's `defer_scope` without unwinding (`rt/src/landing.rs`), so destructors in the frames between do not run, and `tools/skipped_drops` lists them. Every `defer_scope` saves the registers when it starts, which costs time in every call: the stack can't be unwound from a memory fault, because the unwinder finds an entry only for an instruction that is a call, and any function can recover. The stack is cut back the same way to a `runtime.Goexit` that the panic interrupted, which goes on. `runtime.Goexit` runs the deferred calls on top of the stack too, then cuts it back to where the goroutine began.
- Rust code in the runtime that calls a Go function and must clean up after it does so in a deferred call of its own `defer_scope`, not in a `Drop`: a `Drop` would run only after the callers' deferred calls. For the same reason the runtime holds no lock and no borrow while it panics or calls a Go function: the deferred calls would run with it held. Comparing or hashing interface values can panic.
- `recover()` → `gort::panic::recover(recover_frame)`. A function whose body (its literals' included) says `recover` starts with `let recover_frame = gort::panic::deferred_frame("pkg.f");`, which is the panic when the panic's runner is calling this function as the deferred call that named it. A function, which a deferred func value names by its code, names its code too: `gort::panic::deferred_frame_of("pkg.f", self::f)`. So, as in Go, recover stops the panic and returns its value only when the deferred function calls it directly, not in a function that one calls, and not in a deferred call run by a normal return. The function whose deferred call stopped the panic then returns normally with its results' current values.
- A deferred method value or interface method whose method does not say `recover` lets a function the method calls stop the panic. gc does the same when it inlines the method into the wrapper that makes the deferred call, and not when it does not (`-gcflags=-l`).
- `defer recover()` → `gort::panic::deferred_recover(recover_frame)`: run as its function returns normally, it is that function's own call of recover; run by a panic in its function, it stops nothing.
- A panic that leaves `main`, or any goroutine, prints Go's message and exits with status 2.

### 3.13 `go`

`go f(a, b)` evaluates `f`, `a` and `b` now, then runs `f(a, b)` in a new goroutine, which the runtime schedules on one of its worker threads ([goroutines.md](goroutines.md)): `go_spawn(move || f(a, b))`, the receiver of `go x.M(a)` and the captured variables of `go func() { … }()` bound now as `defer` binds them (3.12). Every shape is `Send`, so nothing else changes. A program ends when `main` returns.

### 3.14 Channel send

`ch <- v` → `ch.send(v)`: blocks as Go does; panics on a closed channel; blocks forever on a nil one.

## 4. Expressions

### 4.1 Names, literals and constants

- A local, parameter or package name → its Rust name, read per 1.2.
- `nil` → `nil()` where the Rust around it has its type: a store, a declaration (`var x []T` too), a result, a value sent, an argument of a function that isn't generic, a field of a struct that isn't, a list's or a map's elements after its first, what `append` adds. Elsewhere, as in a list's first element, `Ptr::<T>::nil()`. The zero value of a named type is `T::zero()`. An array, or a type with a Go method called `zero`, keeps `<T as Zero>::zero()`.
- Basic literals → Rust literals of the type `go/types` gives: `1i64`, `2.5f64`, `GoString::lit("…")`. A backquoted literal of several lines stays on several lines, `GoString::lit(r"…")`, unless it holds a character that does not print. A text beside a comparison or `+` is plain: `tag == "host"`, `"line " + n`. Where the Rust around it has its type, as `nil()` does, it is `"…".into()`. A named type's constructor always has it: `Color("red".into())`.
- A number → without its type where the Rust around it has the type: `let x: isize = 40`, `n % 7`, `Money(10)`, `[1isize, 2, 3]`. These are `nil()`'s places, an operand beside one that isn't a constant, an index, and a list's or a map's elements after its first. Elsewhere it keeps its type, as in an interface, a generic call, a shift's count and `let _ =`: Rust makes a number that nothing types an `i32` or an `f64`.
- A character → a character of its type: `b'x'` as a byte, `'x' as i32` as a rune, in parentheses only before `<` and where a method or a cast follows. A constant declared as one, `const Dot = '.'`, and a conversion of one, `byte('x')`, are written the same way. A character that can't be seen, or that joins the one before it, is an escape.
- A constant expression → the named constant it names, or its value from `go/types`. One of an integer type that computes with integers, characters and package constants of that type is computed as in Go: `3*time.Hour` is `time::Duration(3 * time::Hour.0)`, `60 * 60` is `60 * 60`, and `const Half = Limit / 2` is `pub const Half: isize = Limit / 2;`. Go computes it exactly and Rust in the type, so it is written so only when every part of it fits the type, and a shift's count is less than the type's width. A number in it has the type where nothing else gives it, as in `Iface::new(60isize * 60)`. A `case` of a `match` is a pattern, which can't compute, so it is the value.

### 4.2 Composite literals

- A constant of a type parameter over several number types → `<T as GoNum>::from_i64(3i64)`, or `from_u64`, `from_f64` or `from_c128` by its value. Where rounding the constant to a float64 and that to a float32 is not rounding it to a float32, `from_constant` takes both.
- Unexported methods of two packages may share a name in one method set. In an interface that has both, and in a type's descriptor, they are `m·0` and `m·1`, in the order of their keys.
- `T{f: v, …}` → `T { f: v, …, other: zero() }`, every field present. A promoted field is set in its embedded field: `T{a: 1, b: 2}` with `b` in `E` → `T { a: 1, E: E { b: 2, … }, … }`. The fields of `E` are written together, where the first of them is, and the order pass keeps the order Go evaluates them in.
- `[]T{a, b}` → `gort::Slice::from(vec![a, b])`, `[N]T{…}` → `[a, b, …]`, keyed elements placed at their indexes. `[]T{}` → `gort::Slice::<T>::make(0, 0)`. A package whose slice and map literals nest more than 64 deep raises rustc's recursion limit in its crate root, `#![recursion_limit = "…"]`, since each `vec!` expands inside the one around it.
- `[N]T{…}` giving fewer than N elements → `{ let mut a = [zero; N]; a[i] = v; …; a }`, each element stored at its index in the literal's order, the order Go evaluates them in; the zeros are not written out one by one. `[N]T{}` → `[zero; N]`.
- `map[K]V{k: v}` → `gort::Map::from([(k, v)])`; `map[K]V{}` → `gort::Map::<K, V>::new()`.
- `make([]T, n)`, `make(map[K]V)`, `make(chan T)` write their type: `gort::Slice::<T>::make_len(n)`, which evaluates `n` once. Nothing around a literal or a `make` tells Rust its type.
- `&T{…}` → `Ptr::new(T { … })`, a new variable.

### 4.3 Index, slice

- `s[i]` on a slice, array or string → the place read (2), bounds-checked with Go's message: `index out of range [5] with length 3`.
- `m[k]` → `m.get(&k)`, the zero value when absent; `v, ok := m[k]` → `m.get_ok(&k)`.
- `s[lo:hi]` → `s.part(lo..hi)`, and `s.part(lo..)`, `s.part(..hi)`, `s.part(..)`, sharing the array, with Go's bounds checks. With a third index, or a bound that is not an `int`, `s.slice(lo, hi, max)`. On a string, both share the bytes. On an array, the slice shares the array: the array must be a place, and is shared (1.2: slicing takes its address).
- `f[T]`, an instantiation → `f::<T>`.

### 4.4 Selectors

- `x.f` → the place read (2), through embedded fields as `go/types`' selection says.
- `pkg.Name` → `pkg::name`.
- A method value `x.M`, not called → `Func::method("(*main.T).M", move |a, b| x.M(a, b))`, with the method's own parameter names. The closure copies the receiver when it is made, as Go does, so assigning `x` later changes nothing: a copy of the value for a value receiver, the pointer for a pointer receiver. A receiver that is read from somewhere is read into a name first. An interface's method value is `Func::interface_method(x.ty(), "M", …)`, which panics when `x` is nil. A method expression `T.M` is a `Func::method` too.
- A method expression `T.M` → a `gort::Func` taking the receiver as its first argument.
- `*p` of a `*unsafe.Pointer` → `p.load_address()`: a function value's object starts with a word that stands for its function, which Go code sees as the function's one address (`rt/src/func.rs`).

### 4.5 Calls

- `f(a, b)` → `f(a, b)`, arguments copied as Go copies them.
- A variadic parameter `...T` is a `Variadic<T>`, a slice that says it was one, in declarations (`fn f(a: A, Variadic(mut xs): Variadic<T>)`, which binds the slice), function types (`gort::Func<dyn Fn(A, Variadic<T>)>`), method wrappers and natives alike. So `func(...T)` and `func([]T)` are two types, as in Go, and reflect tells them apart (`IsVariadic`, `%T`'s `func(...int)`, `Call` and `CallSlice`).
- `f(a, xs...)` → `f(a, Variadic(xs))`; `f(a, b, c)` to a variadic `...T` → `f(a, variadic![b, c])`, and to a variadic `...any` whose arguments are all converted from other types → `f(a, args![b, c])`.
- `g(f())` with `f` returning several results → `{ let (r1, r2) = f(); g(r1, r2) }`.
- A call of a function value → `f.call((a, b))`, panicking on a nil function as Go does.
- A method call `x.M(a)` is Rust's `x.M(a)`:
  - value receiver → on a copy of `x`, which `x.load()` reads through a pointer: `p.load().M(a)`;
  - pointer receiver → on the pointer: `&x` per 2 when `x` is addressable, which makes `x` shared (1.2). `(*p).M(a)` checks `p` for nil before the call, as `&*p` does, and `p.M(a)` does not;
  - through an interface → the interface's own method of that name (4.6), panicking on nil.
- Methods on a value next to each other share an `impl` block when their receivers write it alike: `func (s Stack[T])` twice do, and `func (s Stack[E])` has a block of its own. A declaration between two of them ends the block, so everything stays in Go's order.
- Methods on a pointer are a trait's, because Rust lets no other crate than the runtime's add methods to `Ptr`: `pub trait StackMethods<T> { … }`, which lists them, and `impl<T> StackMethods<T> for Ptr<Stack<T>> { … }`. They all go where the file's first one is, in Go's order, each with its comments. A type's methods in another file than its declaration stay in that file, in a trait named for it: `StackMethodsInPrint` for `print.go`. A receiver that names the type parameters otherwise has a trait of its own, numbered: `StackMethods2`. A crate exports its traits from `__methods_go`, and the root of a crate that calls another package's methods on pointers has `use go_x::__methods_go::*;`.
- The receiver is `self`. One that the body assigns or takes the address of is a variable under its Go name that starts as `self`.
- A function declared without a body calls what its `//go:linkname` directive names: in its package, in one it imports, or in the runtime's module for the package. The directive may be anywhere in the file, and a function another package implements for it (os's `//go:linkname net_newUnixFile net.newUnixFile`) is named as if the package pulled it; the translator writes those directives on the function before the rules run.
- On macOS the standard library calls C functions through assembly trampolines. `libc_open_trampoline`, declared without a body, is translated from the `//go:cgo_import_dynamic libc_open open "/usr/lib/libSystem.B.dylib"` directive in its file: the function declares the C symbol, linked from that library, and calls `gort::trampoline` with its address, which is what `abi.FuncPCABI0(libc_open_trampoline)` gives.
- A `//go:cgo_import_dynamic` directive that names a package variable of type `unsafe.Pointer` gives the variable its initial value, the address of the imported symbol. In a Windows import such as `LoadLibraryExW%3`, the symbol name ends before the argument count.

### 4.6 Interfaces

- An `any` value is an `Iface`: its dynamic type's descriptor and the boxed value, gc's eface. A value of an interface type with methods is a `NonEmpty`: an itab, which names the interface and the dynamic type and holds the dynamic type's methods in the interface's order, and the boxed value, gc's iface. A named interface type `I` is `pub struct I(pub NonEmpty)` (`Iface` when it has no methods; with a `PhantomData` of its type parameters when it is generic); `go_interface!` gives it Go's copy, `==`, hashing and zero value, and it derefs to its form. Its descriptor (`describe_interface`) has its name and method keys, sorted. A method whose signature mentions a type parameter is keyed by its name alone, since no key can spell the parameter; an assertion or type switch to an interface whose methods mention type parameters, named or not, in a generic function (`x.(Getter[T])`, `case interface{ Get() T }:`) passes the interface's descriptor instead of the keys (`gort::iface::Needs`), which has each method's function type, and the runtime matches such a method by its name and its type, as gc does.
- An unnamed interface type with methods is a newtype of its own, declared once like an unnamed struct (1.1): `Iface_Get_Set_1a2b3c_<T0, T1, T2>`, named by its methods and generic over their parameters' and results' types in its method set's order, so that `interface{ Get() T; Set(T) string }` in a generic function is, for `T = int`, the type `interface{ Get() int; Set(int) string }` is elsewhere: `Iface_Get_Set_1a2b3c_<isize, isize, GoString>`. Its descriptor (`describe_method_set`) keys the methods by name and spells its name from their function types, and its methods are associated functions, as a named interface's are: `<Iface_Get_f04cea_<T>>::Get(&g)`.
- `I`'s methods, its own and those it embeds, are methods of its newtype that call the method at its place in `I`'s method set through the value's itab: `r.Read(p)`. The method comes out of the itab as the function type it was put in with (`self.0.method::<fn(gort::Receiver, gort::Slice<u8>) -> (isize, error)>(0)`), checked: the Rust the rules write has no `unsafe`, which stays in the runtime. A method is called through the receiver's own interface type, whatever interface declares it: through `io::ReadWriter`'s itab for a `ReadWriter`'s `Write`, through the field's type for a method promoted from an embedded interface field. A method of a type parameter's constraint is called on the boxed value (`Iface::new(v)`) by its key in the dynamic type's methods.
- A value enters an interface where `go/types` records an implicit conversion (an assignment, an argument, a return, a send, a composite literal element), as `Iface::new(v)` for `any`, and `I::of(v)` for an interface type `I`, which finds the itab of `I` and `v`'s type (`Iface::new(v).to::<I>()` when `I` has a method named `of`). A constant text is boxed as it is: `Iface::new("done")` holds a Go `string`. Between interface types the value goes through its `any` form: `rw.to_any().to::<io::Writer>()`. Generic code boxes a type parameter's value with `Iface::new`, which keeps an interface value's dynamic type whatever interface type the parameter is.
- `x.(T)` → `x.assert::<T>()` or Go's panic, `interface conversion: …`, which names `x`'s own interface type: a declared interface type's `assert` is the trait `GoInterface`'s, and `Iface`'s says `interface {}`; `v, ok := x.(T)` → `x.assert_ok::<T>()`. `T` may be an interface type too.
- `==` compares the descriptors, then the values; comparing uncomparable values panics as Go does. Operands of two interface types compare as `Iface`s.
- A type's descriptor lists its methods, and its pointer type's (`ptr_methods`), each as `gort::Method::new(key, wrapper as fn(gort::Receiver, A…) -> R)`: the wrapper takes the receiver out of the box. From the wrapper's type the runtime makes, for reflect, the method value's function type and the method value of a receiver (`Value.Method`). A method expression (`Type.Method`) that Go code calls as a function has a type the program already describes, so the runtime finds that type and makes the function from it.
- An instance of a generic type names its type arguments as gc's linker does, not as `%T` does: `main.box[html/template.HTML]`, `main.box[main.local·3]`, `main.box[struct { main.a int }]`. `gort::link_name` spells that from the argument's descriptor. A type declared in a function has gc's number at the end of the name in its `go_metadata!`, counted over the package's functions in the order of its files; only link names show it.
- An unexported name belongs to a package, and reflect says which. In `go_metadata!` a private field is of the package that declares the type, unless the row names another, as in `private("strings") s: GoString` for `type reader strings.Reader`. A method's key holds its package. In the data the runtime makes for reflect, a name of another package than its type's holds that package's path, as in gc's.
- A struct type reflect makes at run time (`reflect.StructOf`) has a descriptor whose methods are those of its embedded fields, in reflect's order, which isn't sorted. Go looks for an interface's methods in one pass over that list, so `Type::missing` does too. A method that comes from an embedded interface panics, as reflect's does.
- `fmt`'s `%v` and `%T`, and `reflect`, read the descriptor.

### 4.7 Operators

| Go | Rust |
| --- | --- |
| `+ - *` on integers | `wrapping_add`, `wrapping_sub`, `wrapping_mul` |
| `/ %` on integers | `go_div`, `go_rem`: truncation, and Go's panic on division by zero. A constant divisor other than 0 and -1 is `x / 8`, `x % 8`, where Rust's answer is Go's |
| `<< >>` | `go_shl`, `go_shr`: a count at or past the width gives 0 (or -1 for a negative signed value shifted right); a negative count panics |
| `&^` | `a & !b` |
| `+` on strings | `a.concat(&b)` |
| `== !=` | `==`, `!=` under Go's equality; a slice, map or function only against nil: `x == nil()` |
| `< <= > >=` | the same (strings compare by bytes) |
| `&& \|\| !` | the same |
| unary `-`, `^` | `wrapping_neg`, `!` |
| `<-ch` | `ch.recv()`; `v, ok := <-ch` → `ch.recv_ok()` |
| `*p` | the place read (2), panicking on nil with Go's message |
| `&x` | the address rule (2) |

Go's own parentheses stay. An operation inside another has them otherwise only where Rust would group the two differently: `a + b*c` is `a + b * c`, and `a + b&c`, which Go reads as `a + (b & c)`, is written so. One before `<` keeps them when it ends in a cast. An operation on a named type computes with the underlying values throughout: `a + b + c` of a `Money` is `Money(a.0 + b.0 + c.0)`.

### 4.8 Conversions

`T(x)` by the kinds of the two types:

- numeric to numeric → `x as R`, with Go's results for floats out of range;
- integer to `string` → the rune's UTF-8 encoding; `string(bytes)`, `[]byte(s)`, `string(runes)`, `[]rune(s)` → copies, element by element through the newtype when the element type is a named byte or rune type;
- between a named type and its underlying type, or two named types of one underlying type → unwrap and wrap the newtype: `T(x.0)`;
- between two struct types with the same fields → field by field: `{ let s = x; T { a: s.a, b: s.b } }`;
- between pointers whose base types have one underlying type → the same pointer: `p.cast::<T>()`. Structs are `#[repr(C)]` and newtypes `#[repr(transparent)]`, so the two base types have one layout. Slicing a named array type casts its pointer to the Rust array the same way;
- `return f()`, `a, b = f()` and `g(f())` convert each of `f`'s results to the type that receives it, as single values do;
- to an interface → `I::of(x)`, or from another interface type `x.to_any().to::<I>()` (4.6);
- `unsafe.Pointer` and `uintptr` → the runtime's pointer conversions.

Type parameters: a generic function becomes a Rust generic function. `any` has no bound, `comparable` is `GoEq`, and a constraint listing types (`~int | ~float64`) becomes a runtime trait with the operations those types share: `GoUnder<Under = U>` when they have one core type `U` that is not a struct, else `GoInteger` for integers, `GoNumber` for real numbers, `GoNumeric` when complex numbers are among them (arithmetic, no order), `GoOrdered` for numbers and strings, `GoBytes` for `[]byte | string`, and `gort::GoSeq<Elem = E>` for slices, arrays and pointers to arrays of `E` (2). A number or string with a core type also has the trait of its class, and a sequence with a core type the sequence bound, so either can be passed on to a function with a wider constraint. The types of a constraint that embeds several others are those in all of them. An array uses `gort::GoArray`, which extends `GoSeq` with its length, so a pointer to a named array has a length even when nil. A union's term that is itself a constraint (`Ordered | Complex`) contributes its own types. A struct core type gives no trait: Go allows such a value only literals and conversions, and a struct type argument (`#[repr(C)]`, the fields in order) is laid out as the unnamed struct is, so `S{X: x}` builds the unnamed struct and `gort::go::reshape::<S, _>(v)` reinterprets it, as `struct{ X int }(s)` reshapes the other way. A value of a type parameter with no core type prints, in `println`, as a value of its type argument does, by its kind. `unsafe.Sizeof`, `Alignof` and `Offsetof` of types the type arguments decide are worked out at run time: the descriptor gives the size, Rust the alignment (a Rust type's alignment is Go's), and `gort::go_offset` lays the fields out as gc does.

An ordered type supports comparison, min, max and addition. A defined string type implements addition by concatenating the underlying strings and wrapping the result in the same type. This also applies to a generic type whose parameters appear only in its marker.

### 4.9 Function literals

`func(a A) R { body }` → `gort::Func::from(move |a: A| -> R { body })`, or `gort::Func::recovering(…)` when the body says `recover` (3.12). Each captured plain variable is copied into the closure where the closure is created; each captured shared variable is its `Ptr`, copied. 1.2 makes the two cases the only ones.

### 4.10 Builtins

| Go | Rust |
| --- | --- |
| `len(x)`, `cap(x)` | `x.len()`, `x.cap()`: 0 for nil |
| `append(s, a, b)` | `s.append(&[a, b])`: grows capacity as Go's runtime does, so sharing after append matches Go |
| `append(s, t...)` | `s.append_slice(&t)`; of a string's bytes, `b.append_str(t)` |
| `copy(dst, src)` | `copy(&dst, &src)`, overlap-safe |
| `make([]T, n, c)`, `make(map[K]V, n)`, `make(chan T, n)` | `gort::Slice::make(n, c)`, `gort::Map::new()` (the map grows as it needs; a hint that is more than a constant or a variable is evaluated first, `{ let _ = n(); … }`), `Chan::new(n)` |
| `new(T)` | `Ptr::<T>::new_zero()` |
| `new(x)`, of a value | `Ptr::new(x)`: a new variable that holds it, an untyped constant as its default type |
| `unsafe.SliceData(s)` | `gort::Slice::data(&s)` on the underlying slice. A defined slice passes `&s.0`, and a type parameter passes `&GoUnder::under(s)`. |
| `delete(m, k)`, `clear(x)` | `m.delete(&k)`, `x.clear()` |
| `close(ch)` | `ch.close()` |
| `min`, `max` | `go_min`, `go_max` (Go's rules for NaN and -0) |
| `complex`, `real`, `imag` | the runtime's complex functions |
| `panic`, `recover` | 3.12 |
| `print`, `println` | write to standard error, as Go does, each value as its underlying type shows it, also when deferred or started with `go` |

A builtin whose operands are one call's results, `copy(f())` or `complex(parts())`, has them as variables: the order pass writes `f1, f2 := f()` before the statement, with the statement's earlier early operations (1.4) before it so the calls keep Go's order, and the builtin takes `f1, f2`.

## 5. Packages and files

- Each Go package becomes a Rust crate. A path whose words are all letters and digits keeps them: `encoding/json` is `go_encoding_json`, and `github.com/google/uuid` is `go_github_com__google_uuid`, with two underscores after a host. After a host, a hyphen between words is two underscores: `github.com/gin-gonic/gin` is `go_github_com__gin__gonic_gin`. Any other path, and one that would be over 50 characters, is `go__`, its readable end and a hash of the whole path, so `a-b`, `a_b` and `a/b` stay distinct and a long path links on Windows. The name depends on the path alone, because programs share their crates. Each source file becomes a Rust module, in the same order. A simple filename keeps its stem and takes `_go`. Other stems start with `__` and encode punctuation by byte, so `x-y.go`, `x.y.go` and `x_y.go` stay distinct.
- A file imports a crate under the same name the emitter uses to refer to its declarations. An import alias from one Go file cannot redirect a reference to a package imported by another file.
- Comments are kept, each beside the Rust of the Go it was beside. The rules mark where a comment can sit: before a declaration, a field, a method of an interface, a constant or variable, an import, a statement, a clause, an element of a composite literal and an argument of a call; at the end of a block, a struct, an interface, a composite literal, a call's arguments and a group of declarations; and after a declaration, a field, a statement, an element and an argument (`rules/positions.go`). The writer puts each of the file's comments at the mark of what follows it in the Go, and takes the marks out (`cmd/go2rust/comments.go`). A comment on the same line after a statement, a field, a constant, an import, a literal's element or an argument stays beside it; after a type, a variable or an interface's method, whose Rust is several items, it goes above. A comment elsewhere inside an expression, or in the arguments of a `go` or `defer` call, which are computed in statements of their own, goes above the statement that holds it. The doc comment of a function, type, field, constant or variable is a `///` comment, and the package's is `//!` at the top of the file; every other comment is a `//` comment. A block comment becomes line comments, since Rust nests `/*` and Go does not. A line that starts `///` or `//!` in Go, which is not documentation there, gets a space after `//`. In a doc comment, a directive such as `//go:noinline` stays a plain line, and lines Go indents are fenced as text, so that `cargo test` does not compile them as Rust; a doc comment that holds a fence of its own is written as plain comments. The comments the translator adds to the Go for itself (`//go2rust:embed`, a pushed `//go:linkname`) are not written.
- A package's tests are the program that `go test` builds: the main package Go generates (`_testmain.go`), the package with its own test files, its `_test` package, and every package between them that Go builds again so that the tests and the package share one copy of it. Each is a crate in `vendor/go/tests/`, named by its import path and a hash of what Go calls it. Its Rust files are the ones beside the package, taken in with `#[path]`; a file whose Rust differs in the test build is written in the test crate instead. `tests/go` is a Cargo test without Rust's harness. It builds the test programs, runs each in its package's folder with the flags `go test` passes, and prints Go's lines. `tests/go/left_out.txt` holds a hash of the path of each file and folder of the module that is not in the output; the runner compares it with the paths Go's `-test.testlogfile` lists, and names on stderr the ones a package looked for. A test program starts its packages in the order Go's linker chooses and gets the `GODEBUG` settings Go links into it, as any program does; the linker's own value of `testing.testBinary` is stored as soon as `testing` has started. The test crates are not default members of the workspace, so `cargo build` never compiles one.
- A small function of a package that can be imported is marked `#[inline]`, so that the Rust compiler can inline a call to it from another crate, as gc inlines a small function across packages. Small is a Go body of 80 syntax nodes or fewer, gc's budget number. No rule writes the mark and none can read it: the writer adds it at the function's doc mark, and the Rust without the marks is byte for byte what it was (`cmd/go2rust/inline.go`). A `main` package, which nothing imports, gets none.
- An exported name is `pub`. Every identifier follows the same Rust keyword and underscore rules. A keyword takes the `r#` prefix, except that `self`, `Self`, `super` and `crate` take a trailing underscore. A Go name ending in underscores gets twice as many plus one (`x_` becomes `x___`). This leaves one trailing underscore for generated names such as `a0_`, `result0_`, `init_x_`, `init_1_`, `_blank0_` and the generic struct marker `_types_`.
- Rust normalizes names to NFC and Go doesn't, so Go's `K` and `K` (the Kelvin sign) are two names that Rust would make one. A name that isn't in NFC becomes its normal form, `·`, and the original code points with their places: `K` is `K·212a_0`. Go names can't contain `·`, so no other name has that spelling. Rust also refuses a few letters, those with a compatibility form that isn't a valid name. Each becomes `_` in the same spelling: `ﷺ` is `_·fdfa_0`. This holds for labels too, and a file with such a name gets an escaped module name.
- Fields and methods use just those rules. A field `Ok` and a method `GoString` keep their names. The receiver identifies the field or method. A method on a pointer named after one the runtime's `Ptr` has, such as `load` or `clone`, takes a trailing underscore, `load_`, and so does an interface's method named after one of the runtime's interface values, such as `get`: Rust would call one where the other is meant. `isMethodOfPtr` and `isMethodOfIface` list the names, and a test reads them from the runtime.
- Locals and parameters keep names used only as types or crates, including `bool`, `usize`, `GoString`, `std` and `gort`. Names that can capture a value or be read as a pattern take a trailing underscore. These include the `go_` family of runtime functions, `copy_string`, `defer_scope`, the constructors `error` and `Variadic`, the variants `Some`, `None`, `Ok` and `Err`, `main_go` and the emitter's own locals such as `defers`, `range_exit` and `range_state`.
- Types and package names protect both the type and value namespaces. A newtype, for instance, declares a constructor. A trailing underscore protects the unqualified names of Rust and the runtime prelude, the emitter's own names, the `go_` prefix of translated crates and the `_go` suffix of file modules. A file imports `Map`, `Func` and `Slice` by name when it uses them. Where the package declares a type of that name, the program has the name and the runtime's is written in full, `gort::Map`. A local type or a type parameter of that name takes a trailing underscore.
- A local binding that would hide a tuple constructor or a package's constant, variable or function gets two more than twice its trailing underscores (`size` becomes `size__` and `x_` becomes `x____`). A local that hides a named result needs the same treatment because `return` still sets the result. If the result itself already has that spelling, the inner name becomes `name_inner_`.
- A type declared in a function is a Rust item, which its whole block sees, so one named like something its package declares or imports is `name_local_`, and one that hides another such type of its function is `name_local_1_`. A type declared in a generic function, or in a method of a generic type, takes all of the function's type parameters, as gc's local types do: `type pair struct{ v T }` in `Pairs[T]` is `struct pair<T>`, named `pair<T>` where it is used, and prints `main.pair[string]` in `Pairs[string]`; a parameter it does not use is held by a marker, as a generic type's is. A generic type declared there takes the function's type parameters before its own: `type T[B any]` in `F[A]` is `struct T<A, B>`, one of its own that hides one of the function's has a `·` after its name, `struct box<T, T·>`; `T[int]` there is `T<A, isize>`, and it prints `main.T[string;int]` in `F[string]`. gc also gives a type declared in a function a number when it is a type argument (`main.U[int;int]·3`); here it has none.
- A blank type, `type _ T`, is dropped, as a blank function is: nothing can name it.
- Standard library packages are translated from their Go source like any other package, except the native tier, which is hand-written Rust (docs/stdlib_boundary.md; `rules.NativePackage`). `internal/runtime/maps`, which Go's runtime imports for its maps, is translated too, and the hand-written runtime reaches it through an adapter (`rt/adapters/`, docs/stdlib_boundary.md): a `main` package's initializer starts with `go_internal_runtime_maps::init()`, then calls `start_packages` in `start_packages.rs`, which starts each other package that has something to start, in the order Go's linker chooses. A package's initializer starts its own imports first, and nothing can tell the standard library's packages' order among themselves, so the list names one of those only where a package from a module comes next that doesn't import it, or none does. A program that starts no package from a module has neither the file nor the call: its initializer calls its imports' instead. `runtime/debug`, `runtime/metrics`, `runtime/pprof` and `runtime/trace` are ordinary Go above a few runtime hooks, so they are translated, and the runtime's modules implement the hooks: settings keep their values, metrics read the collector's and scheduler's counts (zero where the runtime keeps none), a profile or trace cannot be read (reading one panics, or `trace.Start` returns an error).
- A package prints with the runtime's `gort::fmt` in place of the translated `fmt` when the Go types settle what every one of its uses of `fmt` writes (`prints/`). Its calls read the same, `fmt::Println(args![age])`, and only the `use` line differs. The choice belongs to the package, so that one Go print never has two forms in it, and it is the same for every system. Such a use is a call of `Print`, `Println` or `Printf` whose results are not used, or of `Sprint`, `Sprintln` or `Sprintf`. A type is not settled when it, or a type inside it, is an interface, has a `String`, `Error`, `Format` or `GoString` method, contains itself, or is a function, a channel, a complex number or a type parameter; a pointer is settled only as the operand itself, to a struct, slice, array or map. A format has to be a constant whose verbs match its operands. A few verbs, such as `%q`, `%U` and `%p`, always need `fmt`. `os.Stdout` is still where a print goes: a program that has `os` hands it the runtime's prints as `os` starts (`rt/hooks/`), and before that, or without `os`, nothing can have replaced it, so the runtime writes to the standard output itself. A crate that nothing in the output uses any more, as `fmt` and `os` often are, is left out of `vendor/`.
- Go positions: the rules mark where each statement's Rust starts, and where each function's body starts and ends, with Go positions (`rules/positions.go`). The writer turns the marks into a table per Rust file, from its lines and columns back to Go's functions (named as gc names their code: `main.f`, `main.(*T).M`, `main.F[...]`, `main.f.func1`, `main.f-range1`, `main.init.0`), files (as `//line` directives give them) and lines, and removes them after rustfmt, so the Rust reads as it would without them. Each table starts with a hash of its Rust file. Each crate root puts its tables in the linker section `go_lines` through a macro (`rt/lines`) that compares the hash with the file being compiled, and a stack that passes through a changed file is left out with a warning. The program is built with line tables. A `get!`, `set!` or `addr!` has one position for its whole path, so when Go checks the path's pointers and indexes on different lines, the table gives no line for it. The optimizer may merge two calls that differ only in their Go line, so a program's folder has a `.cargo/config.toml` with the flags that stop it (`rt/positions/cargo-config.toml`), and an optimized build without them warns and reports no Go function or line. `runtime.Caller`, `Callers`, `CallersFrames`, `FuncForPC` and `Stack` read the thread's backtrace and the tables (`gort::lines`): a program counter stands for one Go frame. A table also names the Rust item of each function declared at the package level, so `FuncForPC` of a function value's code (`reflect.Value.Pointer`), which stands for the value's Rust closure type, finds the declared function whose item that type is. A deferred call that a panic runs sees `runtime.gopanic` and the frames where the panic began below it, as in Go, where the Rust has unwound them; one that a return runs sees its function at the line gc gives it: the return's, or the body's closing brace when gc doesn't open-code the function's defers. Where the Go doesn't settle which, the line is 0. In a statement of several lines, each call and each operation that can panic has its own line, as gc gives it. A nil pointer is reported at the dot, star or bracket that dereferences it, and an index at its own bracket. The rules mark those expressions too, and the writer matches the words of the Rust before and after rustfmt to find the columns where the Go line changes. A compiler that records no columns, as for Windows, reports line 0 for a line of Rust that holds several Go lines.
- The generated binary crate uses `rt/positions/build.rs`. Debug builds use the compiler's source information at run time. Without that information the runtime prints one warning and returns no frames. Release builds use the compiler's information at link time. The first link establishes addresses. The second includes a `go_pc` section, and the build checks the code layout and source tables against the first link. The release runtime walks return addresses and looks up the preceding instruction without loading debug information or looking up symbols.
- The `go_pc` format is little-endian. The four bytes `GOP2` precede the code section's image-relative offset and a frame count, both u32. Each frame uses three u32 fields for a source record and flags, an inline parent and a code entry relative to the code section. Source records count runs from one across all the `GOL3` tables in section order. The high bits 31, 30, 29 and 28 mark a closure, a defer runner, a panic defer runner and a call through a method value. Frame zero terminates a chain. Sorted pairs of u32 code-relative offsets and frame indices follow. Each pair applies until the next offset. Frame zero also marks gaps and the end of the last run.

## 6. Open choices

These are not decided yet. Each is local, so deciding one does not change any other rule.

- **Interface literals:** an unnamed interface type with methods (`interface{ Unwrap() error }`) is a newtype of `NonEmpty`, generic over its methods' types (1.1, 4.6), so that it is a type of its own, as in Go: `[]interface{ M() }` is not `[]any` in `%T` and reflect, and a type parameter instantiated with it matches what implements it in a type switch. The alternative, `Iface` for every unnamed interface, reads simpler but loses those.
- **Rust-style names:** converting `fooBar` to `foo_bar` reads better, but needs a check that no two names in one scope collide.
