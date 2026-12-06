package main

import "strings"

// PERMANENT: not scaffold — sync is in the hand-written tier
// (stdlib_boundary.go). sync.OnceFunc, OnceValue and OnceValues are generic
// functions over sync.Once in Go's sync; with sync written by hand they are
// too. Each takes the program's func value and returns one that calls it
// the first time and gives every call that first result.
//
// The main package's calls of OnceValue and OnceValues do not reach these:
// their Go source is copied into the program (stdlib_generic_inline.go),
// whose closures return each call's own copy of the result. A package
// translated from source, as html for its entity tables, still calls the
// stub. There the result is cloned for each call: a number or a string is
// its own, and a map, slice or pointer shares what the first call made, as
// in Go. A struct or an error comes back in the first call's cell, so a
// write to one call's result is seen by the next (#660); Go gives each call
// a copy.

// writeSyncOnceFuncStub writes sync's once_func, once_value or once_values
// into the stub crate, generic over the func value's result.
func writeSyncOnceFuncStub(out *strings.Builder, funcName string) bool {
	if funcName != "once_func" && funcName != "once_value" && funcName != "once_values" {
		return false
	}
	concurrent := NeedsConcurrentWrapper()
	fnType := "std::rc::Rc<dyn Fn() -> R>"
	bounds := "R: Clone + 'static"
	once := "std::rc::Rc<std::cell::OnceCell<R>>"
	newOnce := "std::rc::Rc::new(std::cell::OnceCell::new())"
	newFn := "std::rc::Rc::new"
	if concurrent {
		fnType = "std::sync::Arc<dyn Fn() -> R + Send + Sync>"
		bounds = "R: Clone + Send + Sync + 'static"
		once = "std::sync::Arc<std::sync::OnceLock<R>>"
		newOnce = "std::sync::Arc::new(std::sync::OnceLock::new())"
		newFn = "std::sync::Arc::new"
	}
	cellType := wrappedExternalStubType(fnType)
	out.WriteString("    pub fn " + funcName + "<" + bounds + ">(f: " + cellType + ") -> " + cellType + " {\n")
	out.WriteString("        let __f: " + fnType + " = " + externalStubBorrowExpr("f") + ".as_ref().expect(\"sync." + syncOnceGoName(funcName) + " of a nil func\").clone();\n")
	out.WriteString("        let __once: " + once + " = " + newOnce + ";\n")
	out.WriteString("        let __g: " + fnType + " = " + newFn + "(move || __once.get_or_init(|| __f()).clone());\n")
	out.WriteString("        " + wrappedExternalStubExpr(fnType, "__g") + "\n")
	out.WriteString("    }\n")
	return true
}

func syncOnceGoName(funcName string) string {
	switch funcName {
	case "once_func":
		return "OnceFunc"
	case "once_value":
		return "OnceValue"
	}
	return "OnceValues"
}
