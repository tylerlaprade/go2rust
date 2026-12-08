package main

import (
	"go/ast"
	"go/types"
	"strings"
)

// runtime.Error is the interface of the errors the runtime panics with:
// error and the marker method RuntimeError. Its values are carried by the
// error handle, as every error's are (isGoErrorType). What tells them from
// other errors is the error inside: GoRuntimeError, which recover gives for
// a panic the runtime raised, or one of the program's own types that has a
// RuntimeError method. So an assertion to runtime.Error, a type switch case
// for it and errors.As into one check the error inside as well.

// isRuntimeErrorInterface reports whether typ is runtime.Error.
func isRuntimeErrorInterface(typ types.Type) bool {
	return runtimeErrorInterfaceOf(typ) != nil
}

// runtimeErrorInterfaceOf is runtime.Error's method set when typ is
// runtime.Error, and nil otherwise.
func runtimeErrorInterfaceOf(typ types.Type) *types.Interface {
	if typ == nil {
		return nil
	}
	named, ok := types.Unalias(typ).(*types.Named)
	if !ok || named.Obj() == nil || named.Obj().Pkg() == nil {
		return nil
	}
	if named.Obj().Pkg().Path() != "runtime" || named.Obj().Name() != "Error" {
		return nil
	}
	iface, _ := named.Underlying().(*types.Interface)
	return iface
}

// currentRuntimeErrorAssertion is runtime.Error's method set while an
// assertion to runtime.Error (or a type switch case for it) is written, and
// nil while one to error is. The error assertion writers consult it.
var currentRuntimeErrorAssertion *types.Interface

func enterRuntimeErrorAssertion(target types.Type) func() {
	prev := currentRuntimeErrorAssertion
	currentRuntimeErrorAssertion = runtimeErrorInterfaceOf(target)
	return func() { currentRuntimeErrorAssertion = prev }
}

func enterRuntimeErrorAssertionExpr(target ast.Expr) func() {
	var typ types.Type
	if typeInfo := GetTypeInfo(); typeInfo != nil && target != nil {
		typ = typeInfo.GetType(target)
	}
	return enterRuntimeErrorAssertion(typ)
}

// NeedGoRuntimeErrorType marks that the program names GoRuntimeError, which
// the panic and recover helpers define.
func NeedGoRuntimeErrorType() {
	NeedPanicRecover()
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsGoRuntimeErrorName = true
	}
}

// runtimeErrorPayloadTest is a Rust bool expression: whether payload, an
// error payload or a reference to one, is a runtime.Error.
func runtimeErrorPayloadTest(iface *types.Interface, payload string) string {
	NeedGoRuntimeErrorType()
	var b strings.Builder
	b.WriteString("(")
	b.WriteString(payload)
	b.WriteString(".downcast_ref::<GoRuntimeError>().is_some()")
	for _, rustType := range programRuntimeErrorPayloadTypes(iface) {
		b.WriteString(" || ")
		b.WriteString(payload)
		b.WriteString(".downcast_ref::<")
		b.WriteString(rustType)
		b.WriteString(">().is_some()")
	}
	b.WriteString(")")
	return b.String()
}

// programRuntimeErrorPayloadTypes are the error payloads of the program's
// own types that have a RuntimeError method. A pointer's error is the
// pointer an interface value held (GoPointerError) or its pointee.
func programRuntimeErrorPayloadTypes(iface *types.Interface) []string {
	if iface == nil {
		return nil
	}
	errorType := types.Universe.Lookup("error").Type()
	var out []string
	seen := make(map[string]bool)
	add := func(rustType string) {
		if rustType != "" && !seen[rustType] {
			seen[rustType] = true
			out = append(out, rustType)
		}
	}
	for _, candidate := range localInterfaceAssertionCandidates(iface, errorType) {
		if candidate.external {
			continue
		}
		if ptr, ok := types.Unalias(candidate.typ).(*types.Pointer); ok {
			elem := goTypesTypeToRust(ptr.Elem())
			NeedGoPointerError()
			add("GoPointerError<" + elem + ">")
			add(elem)
			continue
		}
		add(goTypesTypeToRust(candidate.typ))
	}
	return out
}

// runtimeErrorHandleTest is a Rust bool expression: whether the error handle
// handle (or a reference to one) holds a runtime.Error.
func runtimeErrorHandleTest(iface *types.Interface, handle string) string {
	var b strings.Builder
	b.WriteString("(*")
	b.WriteString(handle)
	WriteBorrowMethod(&b, false)
	b.WriteString(").as_ref().is_some_and(|__e| ")
	b.WriteString(runtimeErrorPayloadTest(iface, "__e"))
	b.WriteString(")")
	return b.String()
}

// writeRuntimeErrorHandleFilter narrows the Option of an error handle found
// in an interface value to a runtime.Error, in an assertion to it.
func writeRuntimeErrorHandleFilter(out *strings.Builder) {
	if currentRuntimeErrorAssertion == nil {
		return
	}
	out.WriteString(".filter(|__h| ")
	out.WriteString(runtimeErrorHandleTest(currentRuntimeErrorAssertion, "__h"))
	out.WriteString(")")
}

// filterRuntimeErrorCandidates keeps, in an assertion to runtime.Error, the
// error candidates that are runtime.Errors.
func filterRuntimeErrorCandidates(candidates []localInterfaceAssertionCandidate) []localInterfaceAssertionCandidate {
	iface := currentRuntimeErrorAssertion
	if iface == nil {
		return candidates
	}
	var kept []localInterfaceAssertionCandidate
	for _, candidate := range candidates {
		if candidate.typ != nil && types.Implements(candidate.typ, iface) {
			kept = append(kept, candidate)
		}
	}
	return kept
}

// errorSourceRuntimeErrorAssertion reports an assertion err.(runtime.Error)
// of an error value, and runtime.Error's method set.
func errorSourceRuntimeErrorAssertion(e *ast.TypeAssertExpr) (*types.Interface, bool) {
	typeInfo := GetTypeInfo()
	if typeInfo == nil || e == nil || e.Type == nil {
		return nil, false
	}
	iface := runtimeErrorInterfaceOf(typeInfo.GetType(e.Type))
	if iface == nil || !typeAssertionSourceIsGoError(e.X) {
		return nil, false
	}
	return iface, true
}

// writeErrorToRuntimeErrorAssertionCommaOk writes v, ok := err.(runtime.Error):
// v is the error when it is a runtime.Error and nil otherwise.
func writeErrorToRuntimeErrorAssertionCommaOk(out *strings.Builder, e *ast.TypeAssertExpr, iface *types.Interface) bool {
	var source strings.Builder
	if !writeGoErrorOptionValue(&source, e.X) {
		return false
	}
	out.WriteString("({ let __err_value = ")
	out.WriteString(source.String())
	out.WriteString("; let __ok = __err_value.as_ref().is_some_and(|__e| ")
	out.WriteString(runtimeErrorPayloadTest(iface, "__e"))
	out.WriteString("); (")
	writeErrorHandleFromOptionValue(out, "if __ok { __err_value } else { None }")
	out.WriteString(", __ok) })")
	return true
}

// writeErrorToRuntimeErrorAssertionValue writes err.(runtime.Error), the
// error itself, which panics when it is not a runtime.Error.
func writeErrorToRuntimeErrorAssertionValue(out *strings.Builder, e *ast.TypeAssertExpr, iface *types.Interface) bool {
	var source strings.Builder
	if !writeGoErrorOptionValue(&source, e.X) {
		return false
	}
	out.WriteString("{ match ")
	out.WriteString(source.String())
	out.WriteString(" { Some(__e) if ")
	out.WriteString(runtimeErrorPayloadTest(iface, "__e"))
	out.WriteString(" => __e, Some(_) => panic!(\"interface conversion: error is not runtime.Error: missing method RuntimeError\"), None => panic!(\"interface conversion: interface is nil, not runtime.Error\") } }")
	return true
}

// writeErrorsAsRuntimeErrorTarget writes errors.As(err, &re) for re of type
// runtime.Error: the first runtime.Error in err's chain goes into re.
func writeErrorsAsRuntimeErrorTarget(out *strings.Builder, errOption string, target *ast.Ident, iface *types.Interface) {
	NeedGoErrorChain()
	WriteWrapperPrefix(out)
	defer WriteWrapperSuffix(out)
	out.WriteString("{ let mut __as_found = None; for __as_err in go_error_chain(")
	out.WriteString(errOption)
	out.WriteString(") { if ")
	out.WriteString(runtimeErrorPayloadTest(iface, "__as_err"))
	out.WriteString(" { __as_found = Some(__as_err.clone()); break; } } match __as_found { Some(__as_value) => { *")
	out.WriteString(rustIdentForUseWithCapture(target))
	WriteBorrowMethod(out, true)
	out.WriteString(" = Some(__as_value); true } None => false } }")
}

// writeRuntimeErrorMarkerCall writes re.RuntimeError(), which does nothing
// but, as any method call through a nil interface, panics when re is nil.
func writeRuntimeErrorMarkerCall(out *strings.Builder, receiver ast.Expr) {
	out.WriteString("{ let _ = ")
	if ident, ok := unwrapParens(receiver).(*ast.Ident); ok {
		out.WriteString(rustIdentForUseWithCapture(ident))
	} else {
		TranspileExpressionContext(out, receiver, LValue)
	}
	WriteBorrowMethod(out, false)
	out.WriteString(".as_ref().unwrap(); }")
}
