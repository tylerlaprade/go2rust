package main

import (
	"go/ast"
	"strings"
)

// iter.Pull runs its sequence as a coroutine: newcoro makes one, and
// coroswitch hands control to it and waits until it hands control back, or
// the reverse when the coroutine calls it. Go's runtime switches goroutines
// for this; here the coroutine is a thread that takes turns with the
// goroutine that switches to it, so only one of the two runs at a time, as
// in Go. A program that pulls from an iterator is a program with goroutines
// (stdlib_concurrency.go), so its closures can go to that thread. These
// are runtime functions, native-tier code (docs/stdlib_boundary.md).

// writeIterCoroHookBody writes the bodies of iter's runtime hooks newcoro
// and coroswitch.
func writeIterCoroHookBody(out *strings.Builder, fn *ast.FuncDecl, indent string) bool {
	param := RustLocalIdent(functionParamName(fn, 0, "__arg0"))
	switch fn.Name.Name {
	case "newcoro":
		NeedGoCoroutine()
		out.WriteString(indent)
		out.WriteString("let __body = (*")
		out.WriteString(param)
		WriteBorrowMethod(out, false)
		out.WriteString(").clone().expect(\"newcoro of a nil function\");\n")
		out.WriteString(indent)
		out.WriteString("let __coro = ")
		WriteWrapperPrefix(out)
		out.WriteString("coro {}")
		WriteWrapperSuffix(out)
		out.WriteString(";\n")
		out.WriteString(indent)
		out.WriteString("let __handle = __coro.clone();\n")
		out.WriteString(indent)
		out.WriteString("go_coro_new(&__coro, Box::new(move || (__body)(__handle)));\n")
		out.WriteString(indent)
		out.WriteString("__coro\n")
		return true
	case "coroswitch":
		NeedGoCoroutine()
		out.WriteString(indent)
		out.WriteString("go_coro_switch(&")
		out.WriteString(param)
		out.WriteString(");\n")
		return true
	}
	return false
}

// NeedGoCoroutine marks that iter's coroutine hooks need go_coro_new and
// go_coro_switch.
func NeedGoCoroutine() {
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsGoCoroutine = true
	}
}

func generateGoCoroutine(out *strings.Builder) {
	out.WriteString(`
/// A coroutine of iter.Pull: a thread that takes turns with the goroutine
/// that switches to it. coro_runs says whose turn it is; the other one waits.
struct GoCoro {
    state: std::sync::Mutex<GoCoroState>,
    turn: std::sync::Condvar,
}

struct GoCoroState {
    coro_runs: bool,
    // The coroutine's function, until the first switch starts it.
    body: Option<Box<dyn FnOnce() + Send>>,
    thread: Option<std::thread::ThreadId>,
    done: bool,
}

// The coroutines by the address of their *coro.
fn go_coro_registry() -> &'static std::sync::Mutex<std::collections::HashMap<usize, std::sync::Arc<GoCoro>>> {
    static REGISTRY: std::sync::OnceLock<std::sync::Mutex<std::collections::HashMap<usize, std::sync::Arc<GoCoro>>>> = std::sync::OnceLock::new();
    REGISTRY.get_or_init(Default::default)
}

fn go_coro_key<C>(handle: &std::sync::Arc<C>) -> usize {
    std::sync::Arc::as_ptr(handle) as *const () as usize
}

// newcoro: the coroutine that runs body at the first switch to it.
fn go_coro_new<C>(handle: &std::sync::Arc<C>, body: Box<dyn FnOnce() + Send>) {
    let __coro = GoCoro {
        state: std::sync::Mutex::new(GoCoroState { coro_runs: false, body: Some(body), thread: None, done: false }),
        turn: std::sync::Condvar::new(),
    };
    go_coro_registry().lock().unwrap_or_else(|e| e.into_inner()).insert(go_coro_key(handle), std::sync::Arc::new(__coro));
}

// coroswitch: from the coroutine, give the turn back and wait for the next
// switch to it; from anywhere else, give the coroutine the turn, starting it
// the first time, and wait until it gives the turn back or returns.
fn go_coro_switch<C>(handle: &std::sync::Arc<C>) {
    let key = go_coro_key(handle);
    let __coro = go_coro_registry().lock().unwrap_or_else(|e| e.into_inner()).get(&key).cloned()
        .unwrap_or_else(|| panic!("coroswitch on exited coroutine"));
    let mut state = __coro.state.lock().unwrap_or_else(|e| e.into_inner());
    if state.thread == Some(std::thread::current().id()) {
        state.coro_runs = false;
        __coro.turn.notify_all();
        while !state.coro_runs {
            state = __coro.turn.wait(state).unwrap_or_else(|e| e.into_inner());
        }
        return;
    }
    if state.done {
        panic!("coroswitch on exited coroutine");
    }
    state.coro_runs = true;
    if let Some(body) = state.body.take() {
        let __runner = __coro.clone();
        let __thread = std::thread::Builder::new()
            .stack_size(64 << 20)
            .spawn(move || {
                body();
                let mut state = __runner.state.lock().unwrap_or_else(|e| e.into_inner());
                state.done = true;
                state.coro_runs = false;
                go_coro_registry().lock().unwrap_or_else(|e| e.into_inner()).remove(&key);
                __runner.turn.notify_all();
            })
            .expect("coroutine thread");
        state.thread = Some(__thread.thread().id());
    } else {
        __coro.turn.notify_all();
    }
    while state.coro_runs {
        state = __coro.turn.wait(state).unwrap_or_else(|e| e.into_inner());
    }
}
`)
}
