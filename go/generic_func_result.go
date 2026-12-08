package main

import (
	"go/ast"
	"go/types"
	"strconv"
	"strings"
)

// A function of a standard-library package translated from source stays a
// Rust generic, and a function value it returns gives a type parameter's
// value back in a cell, whatever the type argument: iter.Pull's next is
// Fn() -> (Arc<GoCell<Option<V>>>, bool). The program's own func() (int,
// bool) gives an int back bare. A function value the program gets from such
// a call is wrapped in a closure that takes the values out of their cells,
// so the program calls it as it calls its own.

// genericFuncResultAdapter is what wrapping result index of call takes: the
// declared and the instantiated signature of that function value. ok is
// false when the result needs no wrapping, or a wrapping this file does not
// write, such as for a type parameter in a parameter or in a function
// inside the signature.
func genericFuncResultAdapter(call *ast.CallExpr, index int) (declared, instantiated *types.Signature, ok bool) {
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.info == nil || call == nil {
		return nil, nil, false
	}
	fn, found := callFunctionObjectFromTypeInfo(typeInfo, call)
	if !found || fn == nil || fn.Pkg() == nil {
		return nil, nil, false
	}
	if path := fn.Pkg().Path(); !isStdlibPackage(path) || !isSourceMappedPackagePath(path) {
		return nil, nil, false
	}
	declaredCallee := genericCalleeDeclaredSignature(call)
	if declaredCallee == nil || index >= declaredCallee.Results().Len() {
		return nil, nil, false
	}
	callType := typeInfo.GetType(call)
	var instantiatedResult types.Type
	if tuple, isTuple := callType.(*types.Tuple); isTuple {
		if index >= tuple.Len() {
			return nil, nil, false
		}
		instantiatedResult = tuple.At(index).Type()
	} else if index == 0 {
		instantiatedResult = callType
	}
	declared, isFunc := declaredCallee.Results().At(index).Type().Underlying().(*types.Signature)
	if !isFunc || instantiatedResult == nil {
		return nil, nil, false
	}
	instantiated, isFunc = instantiatedResult.Underlying().(*types.Signature)
	if !isFunc || declared.Results().Len() != instantiated.Results().Len() {
		return nil, nil, false
	}
	adapts := false
	for i := 0; i < declared.Params().Len(); i++ {
		if typeMentionsTypeParam(declared.Params().At(i).Type()) {
			return nil, nil, false
		}
	}
	for i := 0; i < declared.Results().Len(); i++ {
		result := declared.Results().At(i).Type()
		if isDirectTypeParamType(result) {
			if !genericFuncResultUnwraps(instantiated.Results().At(i).Type()) {
				return nil, nil, false
			}
			adapts = true
		} else if typeMentionsTypeParam(result) {
			return nil, nil, false
		}
	}
	return declared, instantiated, adapts
}

// genericFuncResultUnwraps reports whether a type argument's value can be
// taken out of the cell the generic returns it in: a value with no nil,
// which the program's own functions give back bare.
func genericFuncResultUnwraps(typ types.Type) bool {
	switch t := typ.Underlying().(type) {
	case *types.Basic:
		return t.Info()&(types.IsBoolean|types.IsNumeric|types.IsString) != 0
	case *types.Struct:
		return true
	}
	return false
}

// writeGenericFuncResultAdapter writes a cell holding the function value in
// the cell name, wrapped so that it gives the program's own results.
func writeGenericFuncResultAdapter(out *strings.Builder, name string, declared, instantiated *types.Signature) {
	rustType := goTypesTypeToRust(instantiated)
	out.WriteString("{ let __generic_fn = (*")
	out.WriteString(name)
	WriteBorrowMethod(out, false)
	out.WriteString(").clone(); ")
	WriteWrapperOptionPrefix(out)
	out.WriteString("__generic_fn.map(|__f| ")
	out.WriteString(GetOuterWrapperType())
	out.WriteString("::new(move |")
	var args []string
	for i := 0; i < instantiated.Params().Len(); i++ {
		arg := "__arg" + strconv.Itoa(i)
		args = append(args, arg)
		if i > 0 {
			out.WriteString(", ")
		}
		out.WriteString(arg)
	}
	out.WriteString("| { let __results = (__f)(")
	out.WriteString(strings.Join(args, ", "))
	out.WriteString("); ")
	results := instantiated.Results().Len()
	value := func(i int) string {
		if results == 1 {
			return "__results"
		}
		return "__results." + strconv.Itoa(i)
	}
	// Each result is taken into a local first: the guard of the cell it is
	// read from must be dropped before the cell is.
	for i := 0; i < results; i++ {
		out.WriteString("let __r")
		out.WriteString(strconv.Itoa(i))
		out.WriteString(" = ")
		if isDirectTypeParamType(declared.Results().At(i).Type()) {
			// The cell holds nothing for the zero value, which the
			// generic cannot make. The program's own function gives a
			// string or a struct back in a cell, and a number bare; either
			// way the value is a copy, not the generic's variable.
			result := instantiated.Results().At(i).Type()
			wrapped := goTypesReturnTypeToRust(result) == goTypesTypeToRustWrapped(result)
			if wrapped {
				WriteWrapperOptionPrefix(out)
			}
			out.WriteString(value(i))
			WriteBorrowMethod(out, false)
			out.WriteString(".as_ref().map(|__go_value| __go_value")
			out.WriteString(goValueCopyCallForType(result))
			out.WriteString(")")
			if wrapped {
				WriteWrapperOptionSuffix(out)
			} else {
				out.WriteString(".unwrap_or_default()")
			}
		} else {
			out.WriteString(value(i))
		}
		out.WriteString("; ")
	}
	if results == 1 {
		out.WriteString("__r0")
	} else {
		out.WriteString("(")
		for i := 0; i < results; i++ {
			if i > 0 {
				out.WriteString(", ")
			}
			out.WriteString("__r")
			out.WriteString(strconv.Itoa(i))
		}
		out.WriteString(")")
	}
	out.WriteString(" }) as ")
	out.WriteString(rustType)
	out.WriteString(")")
	WriteWrapperOptionSuffix(out)
	out.WriteString(" }")
}
