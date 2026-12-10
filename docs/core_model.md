# The core model: cells, pointers and interface values

This is the design that the translator's representation of Go values is moving to. It replaces case-by-case fixes with a few rules that hold everywhere. It is what lets each Go construct have one local translation ([translation_rules.md](translation_rules.md)): when every value has one Rust shape, a construct's rule never needs to ask what surrounds it. It also keeps the output readable, since only the state that Go actually shares ends up in cells. The proposals behind it are #610 (cells and pointers) and #605 (interface values). Tyler's original plan, in the deleted `FUTURE_IMPROVEMENTS.md` (ff6ebf6d8), had the same order: correctness first, with every variable in `Arc<Mutex<…>>`, then escape analysis to narrow where cells are needed.

## Cells

Every Go variable, field and pointee whose address can be taken is held in a cell: `Arc<GoCell<Option<T>>>`. `GoCell` is std's `Mutex` with two changes:

- A lock is never poisoned. A program that recovers from a panic keeps using its variables.
- It reports, instead of hanging, the two ways a cell's lock can stop a program:
  - a goroutine locking a cell it already holds;
  - a goroutine waiting on Go's synchronization (a `sync.Mutex` or `sync.RWMutex`, a channel send or receive, `WaitGroup.Wait`) while it holds a cell.

**The rule:** generated code holds a cell's lock for one read or one write, and runs nothing else while it holds it. A cell's lock is then always the innermost lock a goroutine holds. That makes deadlocks between cells, and between a cell and Go's own synchronization, impossible by construction. In a program without data races, two goroutines never use one cell at the same time unless Go's synchronization orders them, so the lock is never contended for long. A Go program with a data race stays racy, as it is in Go; it does not become undefined behavior in Rust.

What the rule means for the emitters:

- **A method call** takes the receiver's struct under the cell's lock as a pointer and releases the lock before the method runs. This applies to a method promoted from an embedded field too: its forwarder releases the embedded struct's cell the same way. The raw pointer is a stopgap; the receiver becomes a handle copy in step 2 below.
- **A method called through an interface value** copies the value out of its cell, a clone of the boxed trait object as Go copies an interface value, before the method runs, whether the value comes from a variable, a field, an element or a call. A recursive evaluator's `kids[i].Eval(e)` can then reach the same element again.
- **A function value** is taken out of its cell, an `Arc<dyn Fn>` clone, before it is called.
- **A returned interface variable** is copied into a handle of its own. A parameter's handle is the caller's argument, a type switch variable's is the switched value's, and a closure can hold any variable's, while a caller that assigns the result to a variable it already has moves the value out of the result's handle.
- **A sync helper in a field**, a `*sync.Cond` or a `sync.WaitGroup`, is cloned out of the struct, a handle on the same state, before its method runs, so `l.cond.Wait()` waits with `l`'s cell free.
- **A channel send** evaluates the channel and the value first, each in a statement of its own, then sends.
- **An argument or operand** that reads a cell is evaluated into a temporary before the call or the operation that uses it.

Rust keeps a statement's temporaries alive until the statement ends. So a cell read written inside a larger expression, as in `f((*x.lock().unwrap()).clone(), g())`, holds `x` while `g` runs. Reads that sit next to calls must be wrapped in their own `let`.

**When a report fires:** set `GO2RUST_CELL_TRACE=1` and run the program again. The panic message then carries the stack, which leads to the generated line that took the cell, and from there to the emitter. Fix the emitter for the whole construct, not the one program.

Programs without goroutines still use `Rc<RefCell<Option<T>>>`. They move to `Arc<GoCell<…>>` in step 1 below, which retires the goroutine/no-goroutine mode switch and the `_goroutines` twins of the fixtures. `GO2RUST_GOCELL=0` keeps std's `Mutex` in goroutine programs, for comparison.

## Pointers

Today a `*T` is either the pointee's cell or a `GoPtr<T>`. A `GoPtr` is used for a pointer to a slice or array element, and a whole-program pass (`slice_elem_ptr.go`) decides which form each parameter and variable gets. In the target model every `*T` is a `GoPtr<T>`. A `GoPtr` is a variable's cell, a field of a struct in a cell, or an element of a slice or array, so the classification pass goes away.

## Copies

A struct in the generated Rust is a bundle of field cells, and its derived `Clone` clones the cells' handles: a clone shares the fields. Go's copy of a struct is `__go_value_clone`, and every place Go copies a value (an assignment, an argument, a result, a range variable, a send) has to call it instead of `Clone`. A site that calls `Clone` lets the copy write through to the original. That has been found one site at a time: a sort's comparison (#594), an indexed argument and a function value's arguments (`arguments_are_copies`).

In the target model `Clone` is Go's copy. The code that needs a second handle on the same fields, which is the receiver of a pointer method and a few runtime helpers, takes the handle explicitly. This comes with step 2: once a receiver is a handle copy, nothing relies on a clone sharing fields, and `__go_value_clone` goes away.

## Strings

A Go string is an immutable sequence of bytes, which need not be UTF-8: `string(b)` of any `[]byte`, a `\xff` literal, a slice that cuts a rune in half. Today a string is a Rust `String`, which must be UTF-8, so such a program panics in `String::from_utf8(...).unwrap()`. The target is a byte string type for Go's `string`, with `strings`, `strconv` and `unicode/utf8` translated from their Go source, which already works on bytes. Rust's `String` then appears only where the program meets Rust's I/O. Encoding bytes inside a `String` and rewriting the standard library's string functions by hand to decode them is the bridge this replaces, not a step toward it.

## Escape analysis

A local needs a cell only in two cases:

- its address is taken, as `&x` or by calling a pointer method on `x`;
- a closure captures it, and the closure or the function assigns it after the capture.

This can be decided for each function on its own. Once the address is taken the variable is a cell, so nothing needs to follow the pointer. Every other local becomes a plain Rust `let mut`. After this step, `Arc<GoCell<…>>` in the output marks exactly the state that Go shares, which is what a person refactoring the Rust needs to see.

## Interface values

An interface value will carry a descriptor of its Go type, written where the value is boxed (#605). Printing, `%T`, type switches, equality and hashing then go through the descriptor instead of through chains of downcasts. A small native `reflect` over the descriptors lets `fmt` be translated from source.

## Order

1. Cells: GoCell, and the rule above enforced by its reports. Then every program in one mode.
2. Receivers as handle copies instead of raw pointers, and `Clone` as Go's copy. Then every `*T` a `GoPtr`, which deletes the classification.
3. Escape analysis for locals, then for fields, decided package by package.
4. Interface descriptors (#605).
5. Strings as bytes.

Go's own test suite measures each step: `./conformance.py --compare old.jsonl new.jsonl`.
