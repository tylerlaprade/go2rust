package main

import (
	"os"
	"strings"
)

// GoCell is the cell every Go variable, field and pointee is held in, as
// Arc<GoCell<Option<T>>> (docs/core_model.md). It is std's Mutex with two
// differences:
//
//   - A lock is never poisoned. A Go program that recovers from a panic
//     keeps using its variables (#341).
//   - It reports the two ways a cell's lock can hang a program, instead of
//     hanging: a goroutine locking a cell it already holds, and a goroutine
//     waiting on Go's synchronization (a mutex, a channel, a WaitGroup) while
//     it holds a cell, which another goroutine may need before it can let the
//     wait end (#479, #315). Generated code holds a cell only for one read or
//     one write, so a report is a translator bug to fix where the lock was
//     taken.
//
// The runtime is written once for each crate that defines GoSlice, so a
// program of several crates has one GoCell type.
const goCellRuntime = `/// The cell a Go variable, field or pointee is held in: std's Mutex, except
/// that a lock is never poisoned, and that a goroutine that locks a cell it
/// already holds, or waits on Go's synchronization while it holds one,
/// panics with the reason instead of waiting forever.
pub struct GoCell<T> {
    inner: std::sync::Mutex<T>,
}

/// A held GoCell. Dropping it releases the cell.
pub struct GoCellGuard<'a, T> {
    guard: std::sync::MutexGuard<'a, T>,
    addr: usize,
}

thread_local! {
    static GO_CELLS_HELD: std::cell::RefCell<std::vec::Vec<usize>> = const { std::cell::RefCell::new(std::vec::Vec::new()) };
}

impl<T> GoCell<T> {
    pub const fn new(value: T) -> Self {
        GoCell { inner: std::sync::Mutex::new(value) }
    }

    fn go_addr(&self) -> usize {
        self as *const Self as *const () as usize
    }

    pub fn lock(&self) -> std::sync::LockResult<GoCellGuard<'_, T>> {
        let __addr = self.go_addr();
        GO_CELLS_HELD.with(|__held| {
            if __held.borrow().contains(&__addr) {
                panic!("go2rust: a goroutine locked a variable's cell it already holds, which would wait forever; this is a translator bug (docs/core_model.md){}", go_cell_trace());
            }
        });
        let __guard = self.inner.lock().unwrap_or_else(|__poisoned| __poisoned.into_inner());
        GO_CELLS_HELD.with(|__held| __held.borrow_mut().push(__addr));
        Ok(GoCellGuard { guard: __guard, addr: __addr })
    }

    pub fn try_lock(&self) -> std::sync::TryLockResult<GoCellGuard<'_, T>> {
        let __addr = self.go_addr();
        if GO_CELLS_HELD.with(|__held| __held.borrow().contains(&__addr)) {
            return Err(std::sync::TryLockError::WouldBlock);
        }
        let __guard = match self.inner.try_lock() {
            Ok(__guard) => __guard,
            Err(std::sync::TryLockError::Poisoned(__poisoned)) => __poisoned.into_inner(),
            Err(std::sync::TryLockError::WouldBlock) => return Err(std::sync::TryLockError::WouldBlock),
        };
        GO_CELLS_HELD.with(|__held| __held.borrow_mut().push(__addr));
        Ok(GoCellGuard { guard: __guard, addr: __addr })
    }

    pub fn into_inner(self) -> std::sync::LockResult<T> {
        Ok(self.inner.into_inner().unwrap_or_else(|__poisoned| __poisoned.into_inner()))
    }

    pub fn get_mut(&mut self) -> std::sync::LockResult<&mut T> {
        Ok(self.inner.get_mut().unwrap_or_else(|__poisoned| __poisoned.into_inner()))
    }
}

impl<T: Default> Default for GoCell<T> {
    fn default() -> Self {
        GoCell::new(T::default())
    }
}

impl<T: std::fmt::Debug> std::fmt::Debug for GoCell<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Debug::fmt(&self.inner, f)
    }
}

impl<'a, T> std::ops::Deref for GoCellGuard<'a, T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.guard
    }
}

impl<'a, T> std::ops::DerefMut for GoCellGuard<'a, T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.guard
    }
}

impl<'a, T> Drop for GoCellGuard<'a, T> {
    fn drop(&mut self) {
        let __addr = self.addr;
        GO_CELLS_HELD.with(|__held| {
            let mut __cells = __held.borrow_mut();
            if let Some(__i) = __cells.iter().rposition(|__held_addr| *__held_addr == __addr) {
                __cells.remove(__i);
            }
        });
    }
}

impl<'a, T: std::fmt::Debug> std::fmt::Debug for GoCellGuard<'a, T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Debug::fmt(&*self.guard, f)
    }
}

/// With GO2RUST_CELL_TRACE set, a cell report carries the stack, to find
/// the generated code that held the cell.
fn go_cell_trace() -> String {
    if std::env::var_os("GO2RUST_CELL_TRACE").is_some() {
        format!("\n{}", std::backtrace::Backtrace::force_capture())
    } else {
        String::new()
    }
}

/// Called where a goroutine is about to wait on Go's synchronization. A
/// cell it held would stay locked for as long as it waits, and the goroutine
/// it waits for may need that cell first.
pub fn go_cell_check_none_held(__waiting_on: &str) {
    let __held = GO_CELLS_HELD.with(|__held| __held.borrow().len());
    if __held > 0 {
        panic!("go2rust: a goroutine waits on {} while it holds a variable's cell, which can wait forever; this is a translator bug (docs/core_model.md){}", __waiting_on, go_cell_trace());
    }
}
`

// goCellImportNames are the names a module imports from the helper that
// defines GoCell, as goSliceImportNames are for GoSlice.
var goCellImportNames = []string{"GoCell", "GoCellGuard", "go_cell_check_none_held"}

func generateGoCellHelper(out *strings.Builder) {
	out.WriteString(goCellRuntime)
}

// goCellModeEnabled reports whether a cell is a GoCell. GO2RUST_GOCELL=0
// keeps std's Mutex, to compare the two.
func goCellModeEnabled() bool {
	return os.Getenv("GO2RUST_GOCELL") != "0"
}

// GetInnerWrapperTypeForConcurrent is the cell type of goroutine mode, for
// helpers written only for it.
func GetInnerWrapperTypeForConcurrent() string {
	if goCellModeEnabled() {
		return "GoCell"
	}
	return "Mutex"
}

// goCellsInUse reports whether this program's cells are GoCells: in a
// program with goroutines. A program without them still holds its
// variables in Rc<RefCell<..>> until every program has one mode
// (docs/core_model.md), and its helpers do not check cells.
func goCellsInUse() bool {
	return goCellModeEnabled() && NeedsConcurrentWrapper()
}

// withoutCellChecksUnlessInUse drops the calls of go_cell_check_none_held
// from helpers written for a program whose cells are not GoCells.
func withoutCellChecksUnlessInUse(code string) string {
	if goCellsInUse() || !strings.Contains(code, "go_cell_check_none_held(") {
		return code
	}
	var b strings.Builder
	for _, line := range strings.SplitAfter(code, "\n") {
		if strings.Contains(line, "go_cell_check_none_held(\"") {
			continue
		}
		b.WriteString(line)
	}
	return b.String()
}

// cellSpellingForMode adapts a generated file for a program whose cells are
// not GoCells. The helpers and runtime code written for both modes spell a
// goroutine-safe cell fully qualified, std::sync::Arc<GoCell<...>>, and a
// program without goroutines keeps those as dead branches; GoCell is not
// declared there, so they name std's Mutex, as they did before GoCell.
func cellSpellingForMode(code string) string {
	if goCellsInUse() || !strings.Contains(code, "GoCell") {
		return code
	}
	return strings.NewReplacer(
		"std::sync::Arc<GoCell<", "std::sync::Arc<std::sync::Mutex<",
		"std::sync::Arc::new(GoCell::new(", "std::sync::Arc::new(std::sync::Mutex::new(",
	).Replace(code)
}
