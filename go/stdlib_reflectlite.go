package main

import (
	"fmt"
	"go/ast"
	"go/token"
	"go/types"
	"strings"

	"golang.org/x/tools/go/packages"
)

// PERMANENT: not scaffold — internal/reflectlite is in the native tier
// (stdlib_boundary.go): its Go source reads the runtime's type descriptors.
// context.WithValue asks reflectlite.TypeOf(key).Comparable(), and a context
// prints a key's type with TypeOf(key).String(); errors from source asks
// the same of a target.
//
// An interface value here is a box with no Go type in it, so TypeOf reads
// the facts the program recorded for the box's Rust type when it boxed the
// value: the erased operations of program_any_cases.go, which hold the Go
// name and Go's == of a type the program declares. A package that calls
// reflectlite.TypeOf turns those registrations on
// (packageInspectsProgramAnyValues). A basic type is known by its Rust type, so
// int and int64 are both "int" (#459). For a type nothing registered, such as
// an unnamed slice, Comparable and String panic: no Go facts are known.

func init() {
	stdlibMappings["internal/reflectlite.TypeOf"] = transpileReflectliteTypeOf
	stdlibHandlerGuards["internal/reflectlite.TypeOf"] = func(call *ast.CallExpr) bool {
		_, _, ok := reflectliteTypeOfOperand(call)
		return ok
	}
}

// reflectliteTypeOfOperand gives the argument of reflectlite.TypeOf when it
// is a variable of interface type held in a cell, with the interface's
// local name, or "" for an empty interface. Another argument keeps the
// generic stub's call.
func reflectliteTypeOfOperand(call *ast.CallExpr) (*ast.Ident, string, bool) {
	if call == nil || len(call.Args) != 1 {
		return nil, "", false
	}
	ident, ok := unwrapParens(call.Args[0]).(*ast.Ident)
	if !ok || ident.Name == "nil" || isBareLocalInterfaceValue(ident) || isBareAnyReferenceExpr(ident) {
		return nil, "", false
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		return nil, "", false
	}
	typ := typeInfo.GetType(ident)
	if typ == nil {
		return nil, "", false
	}
	iface, ok := types.Unalias(typ).Underlying().(*types.Interface)
	if !ok {
		return nil, "", false
	}
	if iface.NumMethods() == 0 {
		return ident, "", true
	}
	ifaceName, ok := localNamedInterfaceTypeNameFromTypes(typ)
	if !ok {
		return nil, "", false
	}
	return ident, ifaceName, true
}

// transpileReflectliteTypeOf hands type_of_dyn the interface's dynamic value
// as a &dyn Any, or None for a nil interface.
func transpileReflectliteTypeOf(out *strings.Builder, call *ast.CallExpr) {
	operand, ifaceName, ok := reflectliteTypeOfOperand(call)
	if !ok {
		out.WriteString(`unimplemented!("reflectlite.TypeOf of this operand")`)
		return
	}
	var fun strings.Builder
	TranspileExpression(&fun, call.Fun)
	NeedGoAnyRuntimeOps()
	TrackImport("Any")
	out.WriteString("{ let __type_of_holder = ")
	TranspileExpressionContext(out, operand, LValue)
	out.WriteString(".clone(); let __type_of_guard = __type_of_holder")
	WriteBorrowMethod(out, false)
	out.WriteString("; ")
	out.WriteString(fun.String())
	out.WriteString("_dyn(__type_of_guard.as_ref()")
	if ifaceName == "" {
		// A nil interface{} in a slot of a Box<dyn Any> holds GoNilAny.
		NeedGoNilAny()
		out.WriteString(".filter(|__v| !(***__v).is::<GoNilAny>()).map(|__v| &**__v as &dyn Any)")
	} else {
		out.WriteString(".map(|__v| ")
		out.WriteString(goAsAnyCall(goAsAnyQualifyingTraitByName(ifaceName), "(**__v)", "&**__v"))
		out.WriteString(")")
	}
	out.WriteString(") }")
}

// writeReflectliteTypeOfDynStub writes type_of_dyn into the stub crate's
// reflectlite module. The Type it returns holds the Go name, empty when
// unknown, and whether Go can compare the type, None when unknown, as a
// (String, Option<bool>).
func writeReflectliteTypeOfDynStub(out *strings.Builder) {
	result := wrappedExternalStubType("reflectlite_Type")
	none := fmt.Sprintf("%s::new(%s::new(None::<reflectlite_Type>))", GetOuterWrapperType(), externalStubInnerWrapperType())
	out.WriteString("    pub fn type_of_dyn(__value: Option<&dyn Any>) -> " + result + " {\n")
	out.WriteString("        let Some(__value) = __value else { return " + none + " };\n")
	out.WriteString("        let __registered = go_any_runtime_ops_registry().lock().unwrap().get(&__value.type_id()).copied();\n")
	out.WriteString("        let (__name, __comparable) = match __registered {\n")
	out.WriteString("            Some(__ops) => (__ops.type_name.to_string(), Some(__ops.eq.is_some())),\n")
	out.WriteString("            None => match go_reflectlite_basic_type_name(__value) {\n")
	out.WriteString("                Some(__basic) => (__basic.to_string(), Some(true)),\n")
	out.WriteString("                None => (String::new(), None),\n")
	out.WriteString("            },\n")
	out.WriteString("        };\n")
	out.WriteString("        " + wrappedExternalStubExpr("reflectlite_Type", "reflectlite_Type::__go_from((__name, __comparable))") + "\n")
	out.WriteString("    }\n\n")
	out.WriteString("    fn go_reflectlite_basic_type_name(__value: &dyn Any) -> Option<&'static str> {\n")
	for _, basic := range [][2]string{
		{"bool", "bool"}, {"String", "string"}, {"i64", "int"}, {"i8", "int8"}, {"i16", "int16"},
		{"i32", "int32"}, {"u8", "uint8"}, {"u16", "uint16"}, {"u32", "uint32"}, {"u64", "uint64"},
		{"usize", "uintptr"}, {"f32", "float32"}, {"f64", "float64"},
	} {
		out.WriteString("        if __value.is::<" + basic[0] + ">() { return Some(\"" + basic[1] + "\"); }\n")
	}
	out.WriteString("        None\n")
	out.WriteString("    }\n")
}

// writeReflectliteTypeMethodStub writes the methods of the Type
// type_of_dyn returns that context and errors call.
func writeReflectliteTypeMethodStub(out *strings.Builder, methodName string, method externalTypeStubMethod) bool {
	switch methodName {
	case "comparable":
		if method.ParamCount != 0 || len(method.ReturnTypes) != 1 {
			return false
		}
		out.WriteString("    pub fn comparable(&self) -> bool {\n")
		out.WriteString("        match self.downcast_ref::<(String, Option<bool>)>() {\n")
		out.WriteString("            Some((_, Some(__comparable))) => *__comparable,\n")
		out.WriteString("            _ => panic!(\"reflectlite.Type.Comparable: no Go facts are known for this value's type; go2rust registers the types a program puts in an interface\"),\n")
		out.WriteString("        }\n")
		out.WriteString("    }\n")
		return true
	case "string":
		if method.ParamCount != 0 || len(method.ReturnTypes) != 1 {
			return false
		}
		out.WriteString("    pub fn string(&self) -> " + method.ReturnTypes[0] + " {\n")
		out.WriteString("        let __name = match self.downcast_ref::<(String, Option<bool>)>() {\n")
		out.WriteString("            Some((__name, _)) if !__name.is_empty() => __name.clone(),\n")
		out.WriteString("            _ => panic!(\"reflectlite.Type.String: no Go name is known for this value's type; go2rust names the types a program puts in an interface\"),\n")
		out.WriteString("        };\n")
		out.WriteString("        " + wrappedExternalStubExpr("String", "__name") + "\n")
		out.WriteString("    }\n")
		return true
	}
	return false
}

// packageInspectsProgramAnyValues reports whether a standard-library
// package translated from source looks into the interface{} values a
// program hands it: compares two of them, as context compares a key, or
// asks reflectlite.TypeOf about one. Such a value can be of a type the
// program declares, which the package's crate cannot name, so the program
// registers the types it boxes and gives each comparable struct its ==, as
// for a dependency of its own.
func packageInspectsProgramAnyValues(pkg *packages.Package) bool {
	if pkg == nil || pkg.TypesInfo == nil {
		return false
	}
	for _, obj := range pkg.TypesInfo.Uses {
		fn, ok := obj.(*types.Func)
		if ok && fn.Name() == "TypeOf" && fn.Pkg() != nil && fn.Pkg().Path() == "internal/reflectlite" {
			return true
		}
	}
	info := pkg.TypesInfo
	comparesAny := func(x, y ast.Expr) bool {
		for _, operand := range []ast.Expr{x, y} {
			if tv, ok := info.Types[operand]; !ok || tv.IsNil() {
				return false
			}
		}
		return isEmptyInterfaceType(info.Types[x].Type) || isEmptyInterfaceType(info.Types[y].Type)
	}
	found := false
	for _, file := range pkg.Syntax {
		ast.Inspect(file, func(n ast.Node) bool {
			if found {
				return false
			}
			switch n := n.(type) {
			case *ast.BinaryExpr:
				if (n.Op == token.EQL || n.Op == token.NEQ) && comparesAny(n.X, n.Y) {
					found = true
				}
			case *ast.SwitchStmt:
				if n.Tag == nil {
					return true
				}
				for _, stmt := range n.Body.List {
					clause, ok := stmt.(*ast.CaseClause)
					if !ok {
						continue
					}
					for _, value := range clause.List {
						if comparesAny(n.Tag, value) {
							found = true
						}
					}
				}
			}
			return !found
		})
		if found {
			return true
		}
	}
	return false
}
