package main

import (
	"go/ast"
	"go/token"
	"go/types"
	"strings"
)

// sync is a native-tier package (docs/stdlib_boundary.md). sync.Cond is the
// GoCond helper: a *sync.Cond, as a clone of the same condition, and its
// Locker, the lock Wait releases while it waits.
//
// Wait takes a ticket and releases the lock; Signal admits the oldest
// waiting ticket and Broadcast every one, as the runtime's notify list does.
// A waiter takes its lock again before Wait returns.

// NeedGoCond marks that the GoCond helper is needed.
func NeedGoCond() {
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsGoCond = true
	}
}

func generateGoCondHelper(out *strings.Builder, mutex bool, rwMutex bool) {
	out.WriteString(`
// A Locker a sync.Cond waits with.
trait GoCondLocker: Send + Sync {
    fn go_lock(&self);
    fn go_unlock(&self);
}

#[derive(Clone)]
struct GoCondLockerHandle(std::sync::Arc<dyn GoCondLocker>);

impl GoCondLockerHandle {
    fn lock(&self) {
        self.0.go_lock();
    }

    fn unlock(&self) {
        self.0.go_unlock();
    }
}

#[derive(Clone)]
struct GoCond {
    pub l: GoCondLockerHandle,
    // Tickets issued and tickets admitted.
    inner: std::sync::Arc<(std::sync::Mutex<(u64, u64)>, std::sync::Condvar)>,
    is_nil: bool,
}

impl GoCond {
    // A zero sync.Cond, which has no Locker yet.
    fn new() -> Self {
        GoCond::with_locker(GoCondNoLocker)
    }

    fn with_locker<L: GoCondLocker + 'static>(__locker: L) -> Self {
        GoCond {
            l: GoCondLockerHandle(std::sync::Arc::new(__locker)),
            inner: std::sync::Arc::new((std::sync::Mutex::new((0, 0)), std::sync::Condvar::new())),
            is_nil: false,
        }
    }

    // A nil *sync.Cond.
    fn nil() -> Self {
        GoCond { is_nil: true, ..GoCond::new() }
    }

    fn go_is_nil(&self) -> bool {
        self.is_nil
    }

    fn go_ptr_eq(left: &Self, right: &Self) -> bool {
        if left.is_nil || right.is_nil {
            return left.is_nil && right.is_nil;
        }
        std::sync::Arc::ptr_eq(&left.inner, &right.inner)
    }

    fn go_ptr_key(&self) -> usize {
        if self.is_nil { 0 } else { std::sync::Arc::as_ptr(&self.inner) as *const () as usize }
    }

    fn check_nil(&self) {
        if self.is_nil {
            panic!("runtime error: invalid memory address or nil pointer dereference");
        }
    }

    fn wait(&self) {
        self.check_nil();
        let (__state, __ready) = &*self.inner;
        let __ticket = {
            let mut __tickets = __state.lock().unwrap();
            __tickets.0 += 1;
            __tickets.0 - 1
        };
        self.l.unlock();
        go_cell_check_none_held("a sync.Cond");
        {
            let mut __tickets = __state.lock().unwrap();
            while __tickets.1 <= __ticket {
                __tickets = __ready.wait(__tickets).unwrap();
            }
        }
        self.l.lock();
    }

    fn signal(&self) {
        self.check_nil();
        let (__state, __ready) = &*self.inner;
        let mut __tickets = __state.lock().unwrap();
        if __tickets.1 < __tickets.0 {
            __tickets.1 += 1;
        }
        __ready.notify_all();
    }

    fn broadcast(&self) {
        self.check_nil();
        let (__state, __ready) = &*self.inner;
        let mut __tickets = __state.lock().unwrap();
        __tickets.1 = __tickets.0;
        __ready.notify_all();
    }
}

// A zero sync.Cond has no Locker: Wait on it panics, as on Go's nil L.
struct GoCondNoLocker;

impl GoCondLocker for GoCondNoLocker {
    fn go_lock(&self) {
        panic!("runtime error: invalid memory address or nil pointer dereference");
    }

    fn go_unlock(&self) {
        panic!("runtime error: invalid memory address or nil pointer dereference");
    }
}

impl Default for GoCond {
    fn default() -> Self {
        GoCond::new()
    }
}

impl std::fmt::Debug for GoCond {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "Cond")
    }
}
`)
	if mutex {
		out.WriteString(`
impl GoCondLocker for GoMutex {
    fn go_lock(&self) {
        self.lock();
    }

    fn go_unlock(&self) {
        self.unlock();
    }
}
`)
	}
	if rwMutex {
		out.WriteString(`
impl GoCondLocker for GoRWMutex {
    fn go_lock(&self) {
        self.lock();
    }

    fn go_unlock(&self) {
        self.unlock();
    }
}
`)
	}
}

func init() {
	// sync.NewCond(l) is a GoCond over l, a *sync.Mutex or *sync.RWMutex,
	// which are handles already: the Cond shares the lock.
	stdlibMappings["sync.NewCond"] = func(out *strings.Builder, call *ast.CallExpr) {
		NeedGoCond()
		out.WriteString("GoCond::with_locker(")
		if len(call.Args) == 1 {
			writeCondLockerArg(out, call.Args[0])
		}
		out.WriteString(")")
	}
}

// writeCondLockerArg writes the Locker of sync.NewCond(l): &mu of a local
// or a field, or a *sync.Mutex value, each the lock's handle.
func writeCondLockerArg(out *strings.Builder, arg ast.Expr) {
	unary, isAddr := unwrapParens(arg).(*ast.UnaryExpr)
	if isAddr && unary.Op == token.AND {
		if writeBareSyncValueAddress(out, unary.X) {
			return
		}
		TranspileExpressionContext(out, unary.X, LValue)
		out.WriteString(".clone()")
		return
	}
	TranspileExpression(out, arg)
	out.WriteString(".clone()")
}

// writeSyncCondCompositeLiteral writes sync.Cond{L: l} as a GoCond over l,
// and sync.Cond{} as a Cond with no locker yet.
func writeSyncCondCompositeLiteral(out *strings.Builder, lit *ast.CompositeLit) bool {
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		return false
	}
	named, ok := types.Unalias(typeInfo.GetType(lit)).(*types.Named)
	if !ok || !isGoSyncNamedType(named) || isSourceMappedGoSyncNamedType(named) || named.Obj().Name() != "Cond" {
		return false
	}
	NeedGoCond()
	for _, elt := range lit.Elts {
		kv, ok := elt.(*ast.KeyValueExpr)
		if !ok {
			continue
		}
		if key, ok := kv.Key.(*ast.Ident); ok && key.Name == "L" {
			out.WriteString("GoCond::with_locker(")
			writeCondLockerArg(out, kv.Value)
			out.WriteString(")")
			return true
		}
	}
	out.WriteString("GoCond::new()")
	return true
}

// isSyncCondLockerSelector reports whether sel is c.L of a sync.Cond or a
// *sync.Cond: the GoCond's locker handle, c.l, whose Lock and Unlock are
// the lock's own.
func isSyncCondLockerSelector(sel *ast.SelectorExpr) bool {
	if sel.Sel.Name != "L" {
		return false
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		return false
	}
	typ := typeInfo.GetType(sel.X)
	if helper, ok := bareSyncPointerHelper(typ); ok {
		return helper == "GoCond"
	}
	named, ok := types.Unalias(typ).(*types.Named)
	return ok && isGoSyncNamedType(named) && !isSourceMappedGoSyncNamedType(named) && named.Obj().Name() == "Cond"
}
