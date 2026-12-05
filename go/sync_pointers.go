package main

import (
	"go/ast"
	"go/types"
	"strings"
)

// A *sync.Mutex, *sync.RWMutex, *sync.WaitGroup, *sync.Once or *sync.Cond
// is the sync helper itself, not a cell holding one: the helpers are
// handles, so a clone shares the lock as a copy of the pointer does. Each
// helper has a nil of its own, Helper::nil(), equal only to another nil.
// GoMutex and GoCond carry an is_nil flag; WaitGroup, GoRWMutex and GoOnce
// share one state among their nils, which the blocks below add when a
// program has a nil one (NeedSyncPointerNil).

// NeedSyncPointerNil marks that a WaitGroup, GoRWMutex or GoOnce is used as
// a pointer that can be nil.
func NeedSyncPointerNil() {
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsSyncPointerNil = true
	}
}

// bareSyncPointerHelper returns the helper type a pointer to one of sync's
// types is written as. A pointer to an alias of one is a cell (#383).
func bareSyncPointerHelper(typ types.Type) (string, bool) {
	if typ == nil {
		return "", false
	}
	ptr, ok := types.Unalias(typ).(*types.Pointer)
	if !ok {
		return "", false
	}
	if _, isAlias := ptr.Elem().(*types.Alias); isAlias {
		return "", false
	}
	named, ok := ptr.Elem().(*types.Named)
	if !ok || !isGoSyncNamedType(named) || isSourceMappedGoSyncNamedType(named) {
		return "", false
	}
	switch named.Obj().Name() {
	case "Mutex":
		return "GoMutex", true
	case "RWMutex":
		return "GoRWMutex", true
	case "WaitGroup":
		return "WaitGroup", true
	case "Once":
		return "GoOnce", true
	case "Cond":
		return "GoCond", true
	}
	return "", false
}

// bareSyncPointerType reports whether typ is a pointer written as a bare
// sync helper (bareSyncPointerHelper).
func bareSyncPointerType(typ types.Type) bool {
	_, ok := bareSyncPointerHelper(typ)
	return ok
}

// bareSyncPointerNil returns the nil of helper, a sync helper type.
func bareSyncPointerNil(helper string) string {
	noteSyncPointerNilHelper(helper)
	return helper + "::nil()"
}

func noteSyncPointerNilHelper(helper string) {
	switch helper {
	case "WaitGroup", "GoRWMutex", "GoOnce":
		NeedSyncPointerNil()
	}
}

// bareSyncPointerIsNil returns the Rust expression that tells whether
// value, a helper of type helper, is a nil pointer.
func bareSyncPointerIsNil(helper string, value string) string {
	if helper == "GoMutex" {
		return value + ".is_nil"
	}
	noteSyncPointerNilHelper(helper)
	return value + ".go_is_nil()"
}

// bareSyncPointerOrderKey returns a key that orders values of helper nil
// first, then by the address of their shared state.
func bareSyncPointerOrderKey(helper string, value string) string {
	if helper == "GoMutex" {
		return "(!" + value + ".is_nil, if " + value + ".is_nil { 0 } else { std::sync::Arc::as_ptr(&" + value + ".inner) as *const () as usize })"
	}
	noteSyncPointerNilHelper(helper)
	return value + ".go_ptr_key()"
}

// generateSyncPointerNilHelper writes the nil of helper, one of WaitGroup,
// GoRWMutex and GoOnce: one shared state that no other value of the helper
// has, so a nil is told from a pointer to a fresh one.
func generateSyncPointerNilHelper(out *strings.Builder, helper string, concurrent bool) {
	var stateType, stateField, newState string
	switch helper {
	case "WaitGroup":
		stateType = "std::sync::Arc<(std::sync::Mutex<i64>, std::sync::Condvar)>"
		stateField = "count"
		newState = "std::sync::Arc::new((std::sync::Mutex::new(0), std::sync::Condvar::new()))"
	case "GoRWMutex":
		stateType = "std::sync::Arc<(std::sync::Mutex<GoRWMutexState>, std::sync::Condvar)>"
		stateField = "inner"
		newState = "std::sync::Arc::new((std::sync::Mutex::new(GoRWMutexState::default()), std::sync::Condvar::new()))"
	case "GoOnce":
		stateField = "done"
		if concurrent {
			stateType = "std::sync::Arc<std::sync::atomic::AtomicBool>"
			newState = "std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false))"
		} else {
			stateType = "std::rc::Rc<std::cell::RefCell<bool>>"
			newState = "std::rc::Rc::new(std::cell::RefCell::new(false))"
		}
	default:
		return
	}
	shared := "std::sync::Arc"
	if helper == "GoOnce" && !concurrent {
		shared = "std::rc::Rc"
	}
	out.WriteString("\n// A nil *sync." + strings.TrimPrefix(helper, "Go") + ": one state that no other " + helper + " has.\n")
	out.WriteString("impl " + helper + " {\n")
	out.WriteString("    fn nil() -> Self {\n")
	if helper == "GoOnce" && !concurrent {
		out.WriteString("        thread_local! {\n")
		out.WriteString("            static NIL: " + stateType + " = " + newState + ";\n")
		out.WriteString("        }\n")
		out.WriteString("        GoOnce { done: NIL.with(|__nil| __nil.clone()) }\n")
	} else {
		out.WriteString("        static NIL: std::sync::OnceLock<" + stateType + "> = std::sync::OnceLock::new();\n")
		out.WriteString("        let mut __nil = " + helper + "::new();\n")
		out.WriteString("        __nil." + stateField + " = NIL.get_or_init(|| " + newState + ").clone();\n")
		out.WriteString("        __nil\n")
	}
	out.WriteString("    }\n\n")
	out.WriteString("    fn go_is_nil(&self) -> bool {\n")
	out.WriteString("        " + shared + "::ptr_eq(&self." + stateField + ", &Self::nil()." + stateField + ")\n")
	out.WriteString("    }\n\n")
	out.WriteString("    fn go_ptr_eq(left: &Self, right: &Self) -> bool {\n")
	out.WriteString("        " + shared + "::ptr_eq(&left." + stateField + ", &right." + stateField + ")\n")
	out.WriteString("    }\n\n")
	out.WriteString("    fn go_ptr_key(&self) -> usize {\n")
	out.WriteString("        if self.go_is_nil() { 0 } else { " + shared + "::as_ptr(&self." + stateField + ") as *const () as usize }\n")
	out.WriteString("    }\n")
	out.WriteString("}\n")
}

// callReturnsBareSyncPointer reports whether call's one result is a pointer
// to one of sync's types, which the call returns as the bare helper.
func callReturnsBareSyncPointer(call *ast.CallExpr) bool {
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		return false
	}
	return bareSyncPointerType(typeInfo.GetType(call))
}

// exprIsBareSyncPointer reports whether expr is a pointer to one of sync's
// types, which is the bare helper wherever it is held.
func exprIsBareSyncPointer(expr ast.Expr) bool {
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		return false
	}
	return bareSyncPointerType(typeInfo.GetType(expr))
}
