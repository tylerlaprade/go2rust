package main

import (
	"go/ast"
	"go/constant"
	"go/token"
	"go/types"
	"reflect"
	"slices"
	"strconv"
	"strings"
)

type StdlibHandler func(*strings.Builder, *ast.CallExpr)

// statementLevelCalls are the calls a statement makes for their effect
// alone: an expression statement's, a defer's and a go statement's. Any
// other call's results are used.
var statementLevelCalls = map[*ast.CallExpr]bool{}

func GetStdlibHandler(call *ast.CallExpr) StdlibHandler {
	// Handle selector expressions like fmt.Println
	if key, ok := stdlibCallKey(call.Fun); ok {
		if handler, exists := stdlibMappings[key]; exists &&
			(!stdlibCallUsesSourceMappedPackage(call.Fun) || sourceMappedStdlibCallUsesHandler(key)) &&
			(stdlibHandlerGuards[key] == nil || stdlibHandlerGuards[key](call)) {
			if !statementLevelCalls[call] && fmtPrintToTerminalResultUsed(key, call) {
				return func(out *strings.Builder, call *ast.CallExpr) {
					writeFmtPrintResultTuple(out, key, call)
				}
			}
			return handler
		}
	}

	// Handle builtin functions like println, append, len
	if ident, ok := call.Fun.(*ast.Ident); ok {
		if handler, exists := builtinMappings[ident.Name]; exists && isBuiltinCallTarget(ident) {
			return handler
		}
	}

	return nil
}

// fmtPrintToTerminalResultUsed reports whether call prints to the
// terminal, as fmt.Println or fmt.Fprintf(os.Stderr, ...) does, in a place
// that uses its results: n, err := fmt.Println(...).
func fmtPrintToTerminalResultUsed(key string, call *ast.CallExpr) bool {
	switch key {
	case "fmt.Println", "fmt.Print", "fmt.Printf":
		return true
	case "fmt.Fprintln", "fmt.Fprint", "fmt.Fprintf":
		if len(call.Args) == 0 || (key == "fmt.Fprintf" && len(call.Args) < 2) {
			return false
		}
		target := call.Args[0]
		return !fmtFprintfTargetIsStringsBuilder(target) && !fmtFprintfTargetIsByteWriter(target) && !fmtFprintfTargetHasUserWriteMethod(target)
	}
	return false
}

// writeFmtPrintResultTuple prints what call prints and gives its results,
// the number of bytes written and a nil error, for a call whose results the
// program uses: if _, err := fmt.Fprintf(os.Stdout, ...); err != nil.
func writeFmtPrintResultTuple(out *strings.Builder, key string, call *ast.CallExpr) {
	var text strings.Builder
	unwrap := false
	switch key {
	case "fmt.Println":
		transpileFmtSprintln(&text, call)
		unwrap = true
	case "fmt.Print":
		transpileFmtSprint(&text, call)
		unwrap = true
	case "fmt.Printf":
		writeFmtMacroCall(&text, "format!", call, 0)
	case "fmt.Fprintln":
		writeFmtFprintlnFormatCall(&text, call)
	case "fmt.Fprint":
		writeFmtFprintTextFormat(&text, call)
	case "fmt.Fprintf":
		writeFmtMacroCall(&text, "format!", call, 1)
	}
	out.WriteString("{ let __go_print_text: String = ")
	if unwrap {
		out.WriteString("(*")
		out.WriteString(text.String())
		WriteBorrowMethod(out, false)
		out.WriteString(".as_ref().unwrap()).clone()")
	} else {
		out.WriteString(text.String())
	}
	out.WriteString("; ")
	if strings.HasPrefix(key, "fmt.F") && isOsStderr(call.Args[0]) {
		out.WriteString("eprint!")
	} else {
		out.WriteString("print!")
	}
	// The count is a bare int, as the int result of every call the
	// stdlib lowers is.
	out.WriteString("(\"{}\", __go_print_text); (__go_print_text.len() as ")
	out.WriteString(rustIntType())
	out.WriteString(", ")
	out.WriteString(rustEmptyErrorHandleValue())
	out.WriteString(") }")
}

// writeFmtFprintTextFormat writes the text fmt.Fprint(w, ...) writes.
func writeFmtFprintTextFormat(out *strings.Builder, call *ast.CallExpr) {
	out.WriteString("format!(")
	if fmtFprintSpreadsAnySlice(call) {
		out.WriteString("\"{}\", ")
		writeSprintVariadicAny(out, call.Args[1])
	} else if len(call.Args) > 1 {
		writePrintOperandsFormat(out, call.Args[1:], false)
	} else {
		out.WriteString("\"\"")
	}
	out.WriteString(")")
}

func sourceMappedStdlibCallUsesHandler(key string) bool {
	switch key {
	// Go's read the slice through reflectlite, which is not translated:
	// their lowerings call Go's sorts with a swap of the program's slice.
	case "sort.Slice", "sort.SliceStable", "sort.SliceIsSorted":
		return true
	default:
		return false
	}
}

func stdlibCallUsesSourceMappedPackage(expr ast.Expr) bool {
	sel, ok := expr.(*ast.SelectorExpr)
	if !ok {
		return false
	}
	current := sel.X
	for {
		if x, ok := current.(*ast.SelectorExpr); ok {
			current = x.X
			continue
		}
		ident, ok := current.(*ast.Ident)
		if !ok {
			return false
		}
		return isSourceMappedPackagePath(resolveStdlibPackageName(ident.Name))
	}
}

func stdlibCallKey(expr ast.Expr) (string, bool) {
	sel, ok := expr.(*ast.SelectorExpr)
	if !ok {
		return "", false
	}

	parts := []string{sel.Sel.Name}
	current := sel.X
	for {
		if x, ok := current.(*ast.SelectorExpr); ok {
			parts = append([]string{x.Sel.Name}, parts...)
			current = x.X
			continue
		}
		if x, ok := current.(*ast.Ident); ok {
			return resolveStdlibPackageName(x.Name) + "." + strings.Join(parts, "."), true
		}
		return "", false
	}
}

var stdlibMappings map[string]StdlibHandler

// stdlibHandlerGuards hold, for a handler that lowers only some calls of its
// function, the test of a call it lowers. Another call is translated as if
// the function had no handler.
var stdlibHandlerGuards = map[string]func(*ast.CallExpr) bool{}
var builtinMappings map[string]StdlibHandler

func init() {
	stdlibMappings = map[string]StdlibHandler{
		"fmt.Println":                  transpileFmtPrintln,
		"fmt.Printf":                   transpileFmtPrintf,
		"fmt.Print":                    transpileFmtPrint,
		"fmt.Sprintf":                  transpileFmtSprintf,
		"fmt.Sprint":                   transpileFmtSprint,
		"fmt.Sprintln":                 transpileFmtSprintln,
		"fmt.Append":                   transpileFmtAppend,
		"crypto/internal/sysrand.Read": transpileSysrandRead,
		"fmt.Appendf":                  transpileFmtAppendf,
		"fmt.Appendln":                 transpileFmtAppendln,
		"fmt.Fprintln":                 transpileFmtFprintln,
		"fmt.Fprint":                   transpileFmtFprint,
		"fmt.Fprintf":                  transpileFmtFprintf,
		"fmt.Scan":                     transpileFmtScan,
		"fmt.Scanln":                   transpileFmtScanln,
		"fmt.Scanf":                    transpileFmtScanf,
		"fmt.Sscan":                    transpileFmtSscan,
		"fmt.Sscanln":                  transpileFmtSscanln,
		"fmt.Sscanf":                   transpileFmtSscanf,
		"fmt.Fscan":                    transpileFmtFscan,
		"fmt.Fscanln":                  transpileFmtFscanln,
		"fmt.Fscanf":                   transpileFmtFscanf,
		"fmt.Errorf":                   transpileFmtErrorf,
		"strings.ToLower":              transpileStringsToLower,
		"strings.ToUpper":              transpileStringsToUpper,
		"strings.TrimSpace":            transpileStringsTrimSpace,
		"strings.Title":                transpileStringsTitle,
		"strings.Contains":             transpileStringsContains,
		"strings.Index":                transpileStringsIndex,
		"strings.LastIndex":            transpileStringsLastIndex,
		"strings.Count":                transpileStringsCount,
		"strings.Compare":              transpileStringsCompare,
		"strings.Cut":                  transpileStringsCut,
		"strings.HasSuffix":            transpileStringsHasSuffix,
		"strings.HasPrefix":            transpileStringsHasPrefix,
		"strings.TrimSuffix":           transpileStringsTrimSuffix,
		"strings.TrimPrefix":           transpileStringsTrimPrefix,
		"strings.IndexAny":             transpileStringsIndexAny,
		"strings.Split":                transpileStringsSplit,
		"strings.Join":                 transpileStringsJoin,
		"strings.Fields":               transpileStringsFields,
		"strings.Replace":              transpileStringsReplace,
		"strings.ReplaceAll":           transpileStringsReplaceAll,
		"strings.Repeat":               transpileStringsRepeat,
		"strings.EqualFold":            transpileStringsEqualFold,
		"strings.TrimLeft":             transpileStringsTrimLeft,
		"strings.TrimRight":            transpileStringsTrimRight,
		"strings.Trim":                 transpileStringsTrim,
		"strconv.Itoa":                 transpileStrconvItoa,
		"strconv.Atoi":                 transpileStrconvAtoi,
		"strconv.ParseBool":            transpileStrconvParseBool,
		"strconv.FormatFloat":          transpileStrconvFormatFloat,
		"strconv.FormatInt":            transpileStrconvFormatInt,
		"strconv.Quote":                transpileStrconvQuote,
		"errors.New":                   transpileErrorsNew,
		"errors.Is":                    transpileErrorsIs,
		"errors.As":                    transpileErrorsAs,
		"errors.Unwrap":                transpileErrorsUnwrap,
		"errors.Join":                  transpileErrorsJoin,
		"sort.Strings":                 transpileSortStrings,
		"sort.Ints":                    transpileSortInts,
		"sort.Sort":                    transpileSortInterfaceSort,
		"sort.Stable":                  transpileSortInterfaceSort,
		"sort.Search":                  transpileSortSearch,
		"sort.Find":                    transpileSortFind,
		"sort.Slice":                   transpileSortSlice,
		"sort.SliceStable":             transpileSortSliceStable,
		"sort.SliceIsSorted":           transpileSortSliceIsSorted,
		"slices.Sort":                  transpileSlicesSort,
		"slices.SortFunc":              transpileSlicesSortFunc,
		"slices.Contains":              transpileSlicesContains,
		"slices.Delete":                transpileSlicesDelete,
		"slices.Clone":                 transpileSlicesClone,
		"slices.Clip":                  transpileSlicesClip,
		"time.Sleep":                   transpileTimeSleep,
		"time.Now":                     transpileTimeNow,
		"time.Unix":                    transpileTimeUnix,
		"time.After":                   transpileTimeAfter,
		"time.NewTicker":               transpileTimeNewTicker,
		"time.NewTimer":                transpileTimeNewTimer,
		"time.Tick":                    transpileTimeTick,
		"time.AfterFunc":               transpileTimeAfterFunc,
		"context.Background":           transpileContextBackground,
		"context.WithTimeout":          transpileContextWithTimeout,
		"context.WithCancel":           transpileContextWithCancel,
		"context.WithCancelCause":      transpileContextWithCancelCause,
		"os.Remove":                    transpileOsRemove,
		"reflect.TypeOf":               transpileReflectTypeOf,
		"reflect.ValueOf":              transpileReflectValueOf,
		"sync/atomic.LoadInt64":        transpileAtomicLoadInt64,
		"sync/atomic.LoadUint32":       transpileAtomicLoadUint32,
		"sync/atomic.StoreUint32":      transpileAtomicStoreUint32,
		"sync/atomic.LoadPointer":      transpileAtomicLoadPointer,
		"sync/atomic.StorePointer":     transpileAtomicStorePointer,
		"encoding/base64.StdEncoding.EncodeToString": transpileBase64EncodeToString,
		"encoding/base64.StdEncoding.DecodeString":   transpileBase64DecodeString,
		"encoding/json.Marshal":                      transpileJsonMarshal,
		"math.Sqrt":                                  transpileMathSqrt,
		"math.Pow":                                   transpileMathPow,
		"math.Max":                                   transpileMathMax,
		"math.Min":                                   transpileMathMin,
		"unsafe.Sizeof":                              transpileUnsafeSizeof,
		"unsafe.Alignof":                             transpileUnsafeAlignof,
		"unsafe.Offsetof":                            transpileUnsafeOffsetof,
		"unsafe.Add":                                 transpileUnsafeAdd,
		"unsafe.Slice":                               transpileUnsafeSlice,
		"unsafe.String":                              transpileUnsafeString,
		"unsafe.SliceData":                           transpileUnsafeSliceData,
		"unsafe.StringData":                          transpileUnsafeStringData,
		"math/rand.Seed":                             transpileRandSeed,
		"math/rand.Intn":                             transpileRandIntn,
		"math/rand.Float64":                          transpileRandFloat64,
	}

	builtinMappings = map[string]StdlibHandler{
		"print":   transpileBuiltinPrint,
		"println": transpileBuiltinPrintln,
		"append":  transpileAppend,
		"len":     transpileLen,
		"make":    transpileMake,
		"cap":     transpileCap,
		"copy":    transpileCopy,
		"delete":  transpileDelete,
		"clear":   transpileClear,
		"new":     transpileNew,
		"complex": transpileComplex,
		"real":    transpileReal,
		"imag":    transpileImag,
		"panic":   transpilePanic,
		"recover": transpileRecover,
		"close":   transpileClose,
		"min":     transpileMin,
		"max":     transpileMax,
	}
}

func transpileFmtPrint(out *strings.Builder, call *ast.CallExpr) {
	out.WriteString("print!")
	out.WriteString("(")

	if printOperandsNeedDynamicSpacing(call.Args) {
		out.WriteString("\"{}\", ")
		writePrintOperandsDynamicSpacing(out, call.Args)
	} else if len(call.Args) > 0 {
		out.WriteString("\"")
		for i := range call.Args {
			// Print puts a space between two operands only when neither is
			// a string. An interface value is taken to hold a non-string.
			if i > 0 && !printOperandIsString(call.Args[i-1]) && !printOperandIsString(call.Args[i]) {
				out.WriteString(" ")
			}
			out.WriteString("{}")
		}
		out.WriteString("\"")

		for _, arg := range call.Args {
			out.WriteString(", ")
			transpilePrintArgString(out, arg)
		}
	}

	out.WriteString(")")
}

// writePrintOperandsFormat writes the format literal and the arguments of
// a format! call that prints operands as fmt.Print does, or as fmt.Println
// does when line is true: Println puts a space between every two operands
// and ends with a newline, Print puts one only between two non-strings.
func writePrintOperandsFormat(out *strings.Builder, args []ast.Expr, line bool) {
	if !line && printOperandsNeedDynamicSpacing(args) {
		out.WriteString("\"{}\", ")
		writePrintOperandsDynamicSpacing(out, args)
		return
	}
	out.WriteString("\"")
	for i := range args {
		if i > 0 && (line || (!printOperandIsString(args[i-1]) && !printOperandIsString(args[i]))) {
			out.WriteString(" ")
		}
		out.WriteString("{}")
	}
	if line {
		out.WriteString("\\n")
	}
	out.WriteString("\"")
	for _, arg := range args {
		out.WriteString(", ")
		transpilePrintArgString(out, arg)
	}
}

// fmt.Sprint formats its operands as fmt.Print prints them.
func transpileFmtSprint(out *strings.Builder, call *ast.CallExpr) {
	WriteWrapperPrefix(out)
	if call.Ellipsis.IsValid() && len(call.Args) == 1 && isEmptyInterfaceSliceArgument(call.Args[0]) {
		writeSprintVariadicAny(out, call.Args[0])
	} else {
		out.WriteString("format!(")
		writePrintOperandsFormat(out, call.Args, false)
		out.WriteString(")")
	}
	WriteWrapperSuffix(out)
}

// fmt.Sprintln formats its operands as fmt.Println prints them.
func transpileFmtSprintln(out *strings.Builder, call *ast.CallExpr) {
	WriteWrapperPrefix(out)
	if call.Ellipsis.IsValid() && len(call.Args) == 1 && isEmptyInterfaceSliceArgument(call.Args[0]) {
		NeedFormatAnySlice()
		TrackImport("Any")
		out.WriteString("format!(\"{}\\n\", format_any_variadic(&")
		writeSprintVariadicSlice(out, call.Args[0])
		out.WriteString("))")
	} else {
		out.WriteString("format!(")
		writePrintOperandsFormat(out, call.Args, true)
		out.WriteString(")")
	}
	WriteWrapperSuffix(out)
}

// fmt.Append, Appendf and Appendln append to a []byte what Sprint, Sprintf
// and Sprintln format; log's Logger formats each line with them.
func transpileFmtAppend(out *strings.Builder, call *ast.CallExpr) {
	writeFmtAppend(out, call, transpileFmtSprint)
}

func transpileFmtAppendf(out *strings.Builder, call *ast.CallExpr) {
	writeFmtAppend(out, call, transpileFmtSprintf)
}

func transpileFmtAppendln(out *strings.Builder, call *ast.CallExpr) {
	writeFmtAppend(out, call, transpileFmtSprintln)
}

// writeFmtAppend writes fmt.AppendX(b, args...) as append(b, the bytes of
// fmt.SprintX(args...)...): b is evaluated first, and stays nil when
// nothing is formatted.
func writeFmtAppend(out *strings.Builder, call *ast.CallExpr, format StdlibHandler) {
	if len(call.Args) == 0 {
		return
	}
	dst := call.Args[0]
	out.WriteString("{ let mut __fmt_bytes = ")
	switch {
	case isNamedSliceExpression(dst):
		out.WriteString("{ let __slice_holder = ")
		writeNamedSliceInnerHandleClone(out, dst)
		out.WriteString("; let __slice_guard = __slice_holder")
		WriteBorrowMethod(out, false)
		out.WriteString("; __slice_guard.as_ref().map(|__v| __v.clone()).unwrap_or_default() }")
	case isExpressionResultBare(dst):
		out.WriteString("(")
		TranspileExpression(out, dst)
		out.WriteString(").clone()")
	default:
		writeSliceCloneOrEmpty(out, dst)
	}
	out.WriteString("; let __fmt_text = { let __fmt_cell = ")
	format(out, &ast.CallExpr{Fun: call.Fun, Lparen: call.Lparen, Args: call.Args[1:], Ellipsis: call.Ellipsis, Rparen: call.Rparen})
	out.WriteString("; let __fmt_guard = __fmt_cell")
	WriteBorrowMethod(out, false)
	out.WriteString("; __fmt_guard.as_ref().unwrap().clone() }; __fmt_bytes.extend(__fmt_text.as_bytes().iter().cloned()); ")
	WriteWrapperPrefix(out)
	out.WriteString("__fmt_bytes")
	WriteWrapperSuffix(out)
	out.WriteString(" }")
}

func writeSprintVariadicSlice(out *strings.Builder, arg ast.Expr) {
	writeAnySliceHandleArg(out, arg)
}

// writeAnySliceHandleArg writes a []any as the handle the []any formatters
// take. A slice held bare, as rows[0] of a [][]any or a range value over one,
// goes in a handle of its own.
func writeAnySliceHandleArg(out *strings.Builder, arg ast.Expr) {
	arg = unwrapParens(arg)
	// A defined []any holds the slice's handle (#573).
	if writeNamedSliceInnerHandleClone(out, arg) {
		return
	}
	if formatSliceArgumentIsBareValue(arg) {
		WriteWrapperPrefix(out)
		TranspileExpression(out, arg)
		out.WriteString(".clone()")
		WriteWrapperSuffix(out)
		return
	}
	if ident, ok := arg.(*ast.Ident); ok {
		out.WriteString(RustIdentForUse(ident))
		return
	}
	TranspileExpression(out, arg)
}

// writeSprintVariadicAny writes fmt.Sprint(values...) for a []any: a space
// goes between two operands when neither holds a string.
func writeSprintVariadicAny(out *strings.Builder, arg ast.Expr) {
	NeedFormatAny()
	TrackImport("Any")
	out.WriteString("{ let __sprint_values = ")
	writeSprintVariadicSlice(out, arg)
	out.WriteString(".clone(); let __sprint_guard = __sprint_values")
	WriteBorrowMethod(out, false)
	out.WriteString("; let mut __sprint_text = String::new(); let mut __sprint_after_string = true; ")
	out.WriteString("for (__sprint_index, __sprint_value) in __sprint_guard.iter().flatten().enumerate() { ")
	out.WriteString("let __sprint_is_string = __sprint_value.is::<String>(); ")
	out.WriteString("if __sprint_index > 0 && !__sprint_is_string && !__sprint_after_string { __sprint_text.push(' '); } ")
	out.WriteString("__sprint_text.push_str(&format_any(__sprint_value.as_ref())); __sprint_after_string = __sprint_is_string; } ")
	out.WriteString("__sprint_text }")
}

// printOperandsNeedDynamicSpacing reports whether fmt.Print's spacing of
// args depends on what an interface operand holds: a space goes between two
// operands only when neither is a string, and an empty interface holding a
// string counts as one. Only an operand that can be read again without
// side effects is looked into.
func printOperandsNeedDynamicSpacing(args []ast.Expr) bool {
	if len(args) < 2 {
		return false
	}
	for _, arg := range args {
		if printOperandMayHoldString(arg) {
			return true
		}
	}
	return false
}

func printOperandMayHoldString(arg ast.Expr) bool {
	return printOperandSpacing(arg) != printSpacingStatic
}

type printSpacingMode int

const (
	// printSpacingStatic takes the operand's static type.
	printSpacingStatic printSpacingMode = iota
	// printSpacingReread formats the operand as usual and reads it again
	// to ask what it holds: a variable or a chain of field reads.
	printSpacingReread
	// printSpacingValue reads any other interface operand once, an element
	// of a []any, a map entry or a call's result say, into a box of its
	// own, which is both printed and asked what it holds: read twice, it
	// could hold something else the second time.
	printSpacingValue
)

func printOperandSpacing(arg ast.Expr) printSpacingMode {
	typeInfo := GetTypeInfo()
	if typeInfo == nil || !isEmptyInterfaceValueExpr(arg) {
		return printSpacingStatic
	}
	// An element of a []any or an [N]any is read into a box of its own.
	if _, ok := anySequenceElementIndex(arg); ok {
		return printSpacingValue
	}
	if isExpressionResultBare(arg) {
		// A range variable or other bare value is no interface handle.
		return printSpacingStatic
	}
	switch e := unwrapParens(arg).(type) {
	case *ast.Ident:
		if _, isRangeVar := rangeLoopVars[e.Name]; isRangeVar {
			return printSpacingStatic
		}
		if e.Name == "nil" {
			return printSpacingStatic
		}
		return printSpacingReread
	case *ast.SelectorExpr:
		if isPlainSelectorChain(e) {
			return printSpacingReread
		}
	}
	return printSpacingValue
}

func isPlainSelectorChain(expr ast.Expr) bool {
	switch e := unwrapParens(expr).(type) {
	case *ast.Ident:
		return true
	case *ast.SelectorExpr:
		return isPlainSelectorChain(e.X)
	}
	return false
}

// writePrintOperandsDynamicSpacing writes a block that formats args and
// joins them as fmt.Print does, asking each interface operand whether it
// holds a string.
func writePrintOperandsDynamicSpacing(out *strings.Builder, args []ast.Expr) {
	out.WriteString("{ let mut __print_text = String::new(); ")
	for i, arg := range args {
		index := strconv.Itoa(i)
		if printOperandSpacing(arg) == printSpacingValue {
			// The operand is read once into a box, which is printed and
			// asked whether it holds a string.
			NeedFormatAny()
			TrackImport("Any")
			out.WriteString("let __print_value_")
			out.WriteString(index)
			out.WriteString(" = ")
			writeBareAnyBox(out, arg)
			out.WriteString("; let __print_part_")
			out.WriteString(index)
			out.WriteString(" = format_any(__print_value_")
			out.WriteString(index)
			out.WriteString(".as_ref()); let __print_is_string_")
			out.WriteString(index)
			out.WriteString(" = __print_value_")
			out.WriteString(index)
			out.WriteString(".is::<String>() || __print_value_")
			out.WriteString(index)
			out.WriteString(".is::<&'static str>(); ")
		} else {
			out.WriteString("let __print_part_")
			out.WriteString(index)
			out.WriteString(" = format!(\"{}\", ")
			transpilePrintArgString(out, arg)
			out.WriteString("); ")
			out.WriteString("let __print_is_string_")
			out.WriteString(index)
			out.WriteString(" = ")
			writePrintOperandIsString(out, arg)
			out.WriteString("; ")
		}
		if i > 0 {
			prev := strconv.Itoa(i - 1)
			out.WriteString("if !__print_is_string_")
			out.WriteString(prev)
			out.WriteString(" && !__print_is_string_")
			out.WriteString(index)
			out.WriteString(" { __print_text.push(' '); } ")
		}
		out.WriteString("__print_text.push_str(&__print_part_")
		out.WriteString(index)
		out.WriteString("); ")
	}
	out.WriteString("__print_text }")
}

// writePrintOperandIsString writes whether a print operand is a string: a
// read of an interface operand's handle, or its static type.
func writePrintOperandIsString(out *strings.Builder, arg ast.Expr) {
	switch {
	case printOperandSpacing(arg) == printSpacingReread:
		out.WriteString("{ let __print_holder = ")
		TranspileExpressionContext(out, arg, LValue)
		out.WriteString(".clone(); let __print_guard = __print_holder")
		WriteBorrowMethod(out, false)
		out.WriteString("; __print_guard.as_ref().map_or(false, |__value| __value.is::<String>()) }")
	case printOperandIsString(arg):
		out.WriteString("true")
	default:
		out.WriteString("false")
	}
}

// printOperandIsString reports whether a fmt.Print operand is a string, of
// type string or of a type whose underlying type is string.
func printOperandIsString(arg ast.Expr) bool {
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		return false
	}
	typ := typeInfo.GetType(arg)
	if typ == nil {
		return false
	}
	basic, ok := types.Unalias(typ).Underlying().(*types.Basic)
	return ok && basic.Info()&types.IsString != 0
}

func transpileFmtPrintln(out *strings.Builder, call *ast.CallExpr) {
	if writeFmtPrintlnVariadicAny(out, call) {
		return
	}

	out.WriteString("println!")
	out.WriteString("(")

	if len(call.Args) > 0 {
		out.WriteString("\"")
		for i := range call.Args {
			if i > 0 {
				out.WriteString(" ")
			}
			out.WriteString("{}")
		}
		out.WriteString("\"")

		for _, arg := range call.Args {
			out.WriteString(", ")
			transpilePrintArgString(out, arg)
		}
	}

	out.WriteString(")")
}

func writeFmtPrintlnVariadicAny(out *strings.Builder, call *ast.CallExpr) bool {
	if call == nil || !call.Ellipsis.IsValid() || len(call.Args) != 1 {
		return false
	}
	if !isEmptyInterfaceSliceArgument(call.Args[0]) {
		return false
	}
	NeedFormatAnySlice()
	TrackImport("Any")
	out.WriteString("println!(\"{}\", format_any_variadic(&")
	writeAnySliceHandleArg(out, call.Args[0])
	out.WriteString("))")
	return true
}

func isEmptyInterfaceSliceArgument(arg ast.Expr) bool {
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		return false
	}
	elemType := typeInfo.GetSliceElemType(arg)
	if elemType == nil {
		return false
	}
	intf, ok := types.Unalias(elemType).Underlying().(*types.Interface)
	return ok && intf.NumMethods() == 0
}

func transpileBuiltinPrintln(out *strings.Builder, call *ast.CallExpr) {
	transpileBuiltinPrintMacro(out, call, "eprintln!", " ")
}

func transpileBuiltinPrint(out *strings.Builder, call *ast.CallExpr) {
	transpileBuiltinPrintMacro(out, call, "eprint!", "")
}

func transpileBuiltinPrintMacro(out *strings.Builder, call *ast.CallExpr, macro string, separator string) {
	// Go's builtin print and println write to stderr.
	if len(call.Args) == 0 {
		if macro == "eprint!" {
			out.WriteString(`eprint!("")`)
		} else {
			out.WriteString("eprintln!()")
		}
		return
	}

	out.WriteString("{\n")
	for i, arg := range call.Args {
		out.WriteString("            let __go_print_arg_")
		out.WriteString(strconv.Itoa(i))
		out.WriteString(" = ")
		transpileBuiltinPrintArg(out, arg)
		out.WriteString(";\n")
	}
	out.WriteString("            ")
	out.WriteString(macro)
	out.WriteString("(\"")
	for i := range call.Args {
		if i > 0 {
			out.WriteString(separator)
		}
		out.WriteString("{}")
	}
	out.WriteString("\"")
	for i := range call.Args {
		out.WriteString(", __go_print_arg_")
		out.WriteString(strconv.Itoa(i))
	}
	out.WriteString(")\n        }")
}

// transpileBuiltinPrintArg writes the text the builtin print and println
// give an operand.
func transpileBuiltinPrintArg(out *strings.Builder, arg ast.Expr) {
	if writeBuiltinPrintReferenceArg(out, arg) {
		return
	}
	transpilePrintArgString(out, arg)
}

// builtinPrintNonNilAddress stands for the address print and println give
// a non-nil map, channel or func value. The address differs from
// run to run in Go as well; a nil one prints 0x0 there and here.
const builtinPrintNonNilAddress = "0xc000010000"

// writeBuiltinPrintReferenceArg writes what print and println give a map,
// a channel, a func value or an interface value: its address, 0x0 when it
// is nil, and (0x0,0x0) for a nil interface, as Go's runtime prints them.
// An operand that calls or receives is left to the general path, which
// evaluates it once. A pointer keeps the path that prints its handle.
func writeBuiltinPrintReferenceArg(out *strings.Builder, arg ast.Expr) bool {
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		return false
	}
	typ := typeInfo.GetType(arg)
	if typ == nil || (expressionCallsOrReceives(arg) && !isNilConversionOperand(arg)) {
		return false
	}
	nilText, nonNilText := "0x0", builtinPrintNonNilAddress
	switch t := types.Unalias(typ).Underlying().(type) {
	case *types.Map, *types.Chan, *types.Signature:
	case *types.Slice:
		// [len/cap] and the address of the elements.
		if isNilConversionOperand(arg) {
			out.WriteString("\"[0/0]0x0\".to_string()")
			return true
		}
		// Each read is a statement of its own, so no cell is held while
		// the next one reads it.
		out.WriteString("{ let __print_len = ")
		TranspileExpression(out, &ast.CallExpr{Fun: &ast.Ident{NamePos: arg.Pos(), Name: "len"}, Lparen: arg.Pos(), Args: []ast.Expr{arg}, Rparen: arg.End()})
		out.WriteString("; let __print_cap = ")
		TranspileExpression(out, &ast.CallExpr{Fun: &ast.Ident{NamePos: arg.Pos(), Name: "cap"}, Lparen: arg.Pos(), Args: []ast.Expr{arg}, Rparen: arg.End()})
		out.WriteString("; let __print_nil = ")
		TranspileExpression(out, &ast.BinaryExpr{X: arg, OpPos: arg.End(), Op: token.EQL, Y: &ast.Ident{NamePos: arg.End(), Name: "nil"}})
		out.WriteString("; format!(\"[{}/{}]{}\", __print_len, __print_cap, if __print_nil { \"0x0\" } else { \"" + builtinPrintNonNilAddress + "\" }) }")
		return true
	case *types.Interface:
		nilText, nonNilText = "(0x0,0x0)", "(0xc000008000,"+builtinPrintNonNilAddress+")"
	case *types.Basic:
		if t.Kind() != types.UnsafePointer {
			return false
		}
	default:
		return false
	}
	if isNilConversionOperand(arg) {
		out.WriteString("\"" + nilText + "\"")
		return true
	}
	out.WriteString("(if ")
	TranspileExpression(out, &ast.BinaryExpr{X: arg, OpPos: arg.End(), Op: token.EQL, Y: &ast.Ident{NamePos: arg.End(), Name: "nil"}})
	out.WriteString(" { \"" + nilText + "\" } else { \"" + nonNilText + "\" })")
	return true
}

// isNilConversionOperand reports whether arg is nil converted to a type,
// as (func())(nil) or interface{}(nil) is.
func isNilConversionOperand(arg ast.Expr) bool {
	call, ok := unwrapParens(arg).(*ast.CallExpr)
	if !ok || len(call.Args) != 1 {
		return false
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil || !typeInfo.IsTypeConversion(call) {
		return false
	}
	ident, ok := unwrapParens(call.Args[0]).(*ast.Ident)
	return ok && ident.Name == "nil"
}

func transpilePrintArgString(out *strings.Builder, arg ast.Expr) {
	// Print, Println and Sprint print each operand as %v does, even when the
	// call is itself the operand of a %+v: fmt.Printf("%+v", fmt.Sprint(x))
	// prints x without field names (#330).
	withPrintArgPlusVVerb(false, 0, func() {
		if formatArgSetsPlusFlag(arg) {
			writeFormatPlusScope(out, false, func(out *strings.Builder) {
				transpilePrintArgStringValue(out, arg)
			})
			return
		}
		transpilePrintArgStringValue(out, arg)
	})
}

func transpilePrintArgStringValue(out *strings.Builder, arg ast.Expr) {
	if ident, ok := arg.(*ast.Ident); ok && ident.Name == "nil" {
		// An untyped nil operand prints as <nil>.
		out.WriteString("\"<nil>\".to_string()")
		return
	}
	if single, ok := printArgIsBasicFloat(arg); ok {
		NeedGoFloatString()
		// A let releases the operand's lock guards before the next operand
		// takes them, as format! does; a bare call would keep them to the
		// end of the print statement.
		out.WriteString("{ let __text = go_float_string((")
		transpilePrintArg(out, arg)
		out.WriteString(") as f64, ")
		if single {
			out.WriteString("true")
		} else {
			out.WriteString("false")
		}
		out.WriteString("); __text }")
		return
	}
	out.WriteString("format!(\"{}\", ")
	if !writeRangeRunePrintArg(out, arg) {
		transpilePrintArg(out, arg)
	}
	out.WriteString(")")
}

// writeRangeRunePrintArg writes the rune r of for i, r := range s, held as
// a Rust char, as the number Go prints for it: fmt.Println(r) prints 233
// for 'é', not é.
func writeRangeRunePrintArg(out *strings.Builder, arg ast.Expr) bool {
	ident, ok := unwrapParens(arg).(*ast.Ident)
	if !ok {
		return false
	}
	if varType, isRangeVar := rangeLoopVars[ident.Name]; !isRangeVar || varType != "char" || identShadowsRangeVar(ident) {
		return false
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		return false
	}
	typ := typeInfo.GetType(ident)
	if typ == nil || typeHasGoStringMethod(typ) {
		return false
	}
	basic, ok := types.Unalias(typ).Underlying().(*types.Basic)
	if !ok || basic.Kind() != types.Int32 {
		return false
	}
	out.WriteString("(")
	out.WriteString(rustIdentForUseWithCapture(ident))
	out.WriteString(" as i32)")
	return true
}

// writeLocalInterfaceTypeNameFormatArg writes %T of a value of one of the
// program's interfaces, an ident held in a cell, as the type of the value it
// holds: the trait object's __go_as_any, matched against every type of the
// package that implements the interface.
// localInterfaceDynamicTypeName is a Rust type a value of one of the
// program's interfaces can hold, with its Go name.
type localInterfaceDynamicTypeName struct{ rust, goName string }

// localInterfaceDynamicTypeNames are the types a value of typ, an
// interface of the package being translated, can hold, and the interface's
// trait name.
func localInterfaceDynamicTypeNames(typ types.Type) ([]localInterfaceDynamicTypeName, string, bool) {
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typ == nil {
		return nil, "", false
	}
	if _, ok := transpiledNamedInterfaceTypeNameFromTypes(typ); !ok {
		return nil, "", false
	}
	iface, ok := typ.Underlying().(*types.Interface)
	if !ok || iface.NumMethods() == 0 {
		return nil, "", false
	}
	// Only an interface of the package being translated: its implementors
	// and their pointer wrappers are in this crate, under these names.
	named, ok := types.Unalias(typ).(*types.Named)
	if !ok || named.Obj() == nil || named.Obj().Pkg() == nil || typeInfo.pkg == nil || named.Obj().Pkg() != typeInfo.pkg {
		return nil, "", false
	}
	// The names are matched here rather than through __go_type_name, whose
	// parameter is a Send + Sync Any in some programs with goroutines while
	// __go_as_any returns a plain one.
	var names []localInterfaceDynamicTypeName
	ifaceName, _ := transpiledNamedInterfaceTypeNameFromTypes(typ)
	scope := named.Obj().Pkg().Scope()
	for _, name := range scope.Names() {
		tn, ok := scope.Lookup(name).(*types.TypeName)
		if !ok || tn.IsAlias() || types.IsInterface(tn.Type()) {
			continue
		}
		if named, ok := tn.Type().(*types.Named); ok && named.TypeParams().Len() > 0 {
			// A generic declaration has no Rust type of its own; its
			// instances fall back below.
			continue
		}
		if sourceMappedDeclIsPruned(tn) {
			// Dead code elimination left the type out of the crate.
			continue
		}
		if types.Implements(tn.Type(), iface) {
			rustType, rustOK := anyCloneRustType(tn.Type())
			goName, goOK := goDynamicTypeName(tn.Type())
			if rustOK && goOK {
				names = append(names, localInterfaceDynamicTypeName{rustType, goName})
			}
		}
		if _, isFunc := tn.Type().Underlying().(*types.Signature); isFunc {
			// A defined func type gets no pointer wrapper.
			continue
		}
		if ptr := types.NewPointer(tn.Type()); types.Implements(ptr, iface) {
			// A *T in one of the program's interfaces is boxed in the
			// pointer wrapper, not as the handle.
			if goName, ok := goDynamicTypeName(ptr); ok {
				names = append(names, localInterfaceDynamicTypeName{pointerLocalInterfaceWrapperNameForUse(tn.Name(), ifaceName), goName})
			}
		}
	}
	slices.SortFunc(names, func(a, b localInterfaceDynamicTypeName) int { return strings.Compare(a.rust, b.rust) })
	// Two Go types can share a Rust type, as defined func types do; a Rust
	// type that stands for more than one Go name is left to the fallback
	// rather than named wrongly.
	names = slices.DeleteFunc(names, func(n localInterfaceDynamicTypeName) bool {
		count := 0
		for _, other := range names {
			if other.rust == n.rust {
				count++
			}
		}
		return count > 1
	})
	return names, ifaceName, true
}

// writeDynamicTypeNameChain writes the Go name of the type of the &dyn Any
// anyExpr, one of names or else its Rust name.
func writeDynamicTypeNameChain(out *strings.Builder, names []localInterfaceDynamicTypeName, anyExpr string) {
	out.WriteString("{ let __any = ")
	out.WriteString(anyExpr)
	out.WriteString("; ")
	for _, n := range names {
		out.WriteString("if __any.is::<")
		out.WriteString(n.rust)
		out.WriteString(">() { ")
		out.WriteString(strconv.Quote(n.goName))
		out.WriteString(" } else ")
	}
	out.WriteString("{ std::any::type_name_of_val(__any) } }")
}

func writeLocalInterfaceTypeNameFormatArg(out *strings.Builder, arg ast.Expr) bool {
	ident, ok := unwrapParens(arg).(*ast.Ident)
	if !ok {
		return false
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		return false
	}
	typ := typeInfo.GetType(ident)
	if typ == nil {
		return false
	}
	names, ifaceName, ok := localInterfaceDynamicTypeNames(typ)
	if !ok {
		return false
	}
	// An interface that embeds two others inherits __go_as_any from both,
	// so the call names one of them.
	qualifyingTrait := goAsAnyQualifyingTraitByName(ifaceName)
	var chain strings.Builder
	writeChain := func(value, ref string) {
		writeDynamicTypeNameChain(&chain, names, goAsAnyCall(qualifyingTrait, value, ref))
	}
	if isVarBare(ident.Name) && !rangeVarHoldsWrappedCell(ident) {
		writeChain(RustIdentForUse(ident), RustIdentForUse(ident))
		out.WriteString(chain.String())
		return true
	}
	writeChain("__iface", "&**__iface")
	out.WriteString("{ let __type_name = match ")
	out.WriteString(RustIdentForUse(ident))
	WriteBorrowMethod(out, false)
	out.WriteString(".as_ref() { Some(__iface) => ")
	out.WriteString(chain.String())
	out.WriteString(", None => \"<nil>\" }; __type_name }")
	return true
}

// writeErrorTypeNameFormatArg writes %T of an error value: the name of the
// error it holds, not of its text (DEV-186). The package's own error types
// are matched by downcasting: "main.T" for one whose Error has a value
// receiver, "*main.T" for a pointer receiver. A wrap from fmt.Errorf with
// %w is *fmt.wrapError, and errors.Join's error *errors.joinError (as is a
// fmt.Errorf with several %w, which Go calls *fmt.wrapErrors). Any other
// error, as errors.New and fmt.Errorf without %w make, is
// *errors.errorString. A nil error is <nil>.
func writeErrorTypeNameFormatArg(out *strings.Builder, arg ast.Expr) bool {
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.pkg == nil {
		return false
	}
	if !isGoErrorType(typeInfo.GetType(arg)) {
		return false
	}
	var value strings.Builder
	if !writeGoErrorOptionValue(&value, arg) {
		return false
	}
	errorIface, ok := types.Universe.Lookup("error").Type().Underlying().(*types.Interface)
	if !ok {
		return false
	}
	type namedRustType struct{ rust, goName string }
	var names []namedRustType
	addErrorTypes := func(pkg *types.Package) {
		scope := pkg.Scope()
		for _, name := range scope.Names() {
			tn, ok := scope.Lookup(name).(*types.TypeName)
			if !ok || tn.IsAlias() || types.IsInterface(tn.Type()) || sourceMappedDeclIsPruned(tn) {
				continue
			}
			if named, ok := tn.Type().(*types.Named); !ok || named.TypeParams().Len() > 0 {
				continue
			}
			if _, isFunc := tn.Type().Underlying().(*types.Signature); isFunc {
				continue
			}
			rustType, ok := anyCloneRustType(tn.Type())
			if !ok {
				continue
			}
			goType := types.Type(nil)
			if types.Implements(tn.Type(), errorIface) {
				goType = tn.Type()
			} else if types.Implements(types.NewPointer(tn.Type()), errorIface) {
				goType = types.NewPointer(tn.Type())
			}
			if goType == nil {
				continue
			}
			if goName, ok := goDynamicTypeName(goType); ok {
				names = append(names, namedRustType{rustType, goName})
			}
		}
	}
	addErrorTypes(typeInfo.pkg)
	for _, imported := range typeInfo.pkg.Imports() {
		if imported == nil || imported.Scope() == nil || !isSourceMappedPackagePath(imported.Path()) || isStubBackedStdlibPackagePath(imported.Path()) {
			continue
		}
		addErrorTypes(imported)
	}
	slices.SortFunc(names, func(a, b namedRustType) int { return strings.Compare(a.rust, b.rust) })
	NeedGoErrorChain()
	out.WriteString("{ let __err = ")
	out.WriteString(value.String())
	out.WriteString("; let __type_name: &'static str = match __err.as_ref() { None => \"<nil>\", Some(__e) => ")
	for _, n := range names {
		out.WriteString("if __e.downcast_ref::<")
		out.WriteString(n.rust)
		out.WriteString(">().is_some() { ")
		out.WriteString(strconv.Quote(n.goName))
		out.WriteString(" } else ")
	}
	out.WriteString("if let Some(__wrap) = __e.downcast_ref::<GoWrapError>() { if __wrap.many { \"*errors.joinError\" } else { \"*fmt.wrapError\" } } else { \"*errors.errorString\" } }; __type_name }")
	return true
}

// rangeVarHoldsWrappedCell reports whether ident is a range loop variable
// whose value is a cell: the value of "for _, s := range shapes" for a
// []Shape of a local interface Shape. It is not bare, though range
// variables usually are.
func rangeVarHoldsWrappedCell(ident *ast.Ident) bool {
	varType, ok := rangeLoopVars[ident.Name]
	return ok && !identShadowsRangeVar(ident) && isWrappedRangeVarType(varType)
}

// writeComplexPrintArg writes a complex operand as fmt prints it with %v:
// (1-2i), each part a float as %g writes it and the imaginary part with
// its sign. num::Complex's Display writes 1-2i.
func writeComplexPrintArg(out *strings.Builder, arg ast.Expr) bool {
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.GetType(arg) == nil {
		return false
	}
	basic, ok := types.Unalias(typeInfo.GetType(arg)).Underlying().(*types.Basic)
	if !ok || basic.Info()&types.IsComplex == 0 {
		return false
	}
	single := "false"
	if basic.Kind() == types.Complex64 {
		single = "true"
	}
	NeedGoFloatString()
	out.WriteString("{ let __complex = ")
	writeUnwrappedForFormat(out, arg)
	out.WriteString("; let __im = go_float_string(__complex.im as f64, " + single + "); ")
	out.WriteString("format!(\"({}{}{}i)\", go_float_string(__complex.re as f64, " + single + "), ")
	out.WriteString("if __im.starts_with('-') || __im.starts_with('+') { \"\" } else { \"+\" }, __im) }")
	return true
}

// printArgIsBasicFloat reports whether a print operand is a float32 or a
// float64 that is not of a named type, and whether it is a float32. fmt
// prints such a value as %v; Rust's Display has no exponent form.
func printArgIsBasicFloat(arg ast.Expr) (single bool, ok bool) {
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		return false, false
	}
	argType := typeInfo.GetType(arg)
	if argType == nil {
		return false, false
	}
	basic, isBasic := types.Unalias(argType).(*types.Basic)
	if !isBasic {
		return false, false
	}
	switch basic.Kind() {
	case types.Float32:
		return true, true
	case types.Float64, types.UntypedFloat:
		return false, true
	}
	return false, false
}

func writeFormatAnyPrintArg(out *strings.Builder, arg ast.Expr) {
	NeedFormatAny()
	var payload strings.Builder
	if writeBareAnyPayloadRef(&payload, arg) {
		out.WriteString("format_any(")
		out.WriteString(payload.String())
		out.WriteString(")")
		return
	}
	// The argument reads the variable through its handle. In a program with
	// goroutines that is a lock, and it is held until the statement ends
	// unless the argument is a block of its own. Without the block, a
	// statement that prints the same variable twice waits on itself forever.
	if NeedsConcurrentWrapper() {
		out.WriteString("{ let __text = ")
		defer out.WriteString("; __text }")
	}
	// A nil interface value prints as <nil>.
	out.WriteString("match ")
	if ident, ok := arg.(*ast.Ident); ok {
		// In a goroutine or closure, x is the copy it captured, x_thread.
		out.WriteString(rustIdentForUseWithCapture(ident))
	} else if _, ok := arg.(*ast.SelectorExpr); ok {
		TranspileExpressionContext(out, arg, LValue)
	} else {
		out.WriteString("(")
		TranspileExpression(out, arg)
		out.WriteString(")")
	}
	WriteBorrowMethod(out, false)
	out.WriteString(".as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => \"<nil>\".to_string() }")
}

// isBareAnyPayloadVar reports whether the variable name is bound to the
// Box<dyn Any> of an interface{} value itself, as a range variable of a
// []any is, rather than to a cell holding it.
func isBareAnyPayloadVar(name string) bool {
	rustType := ""
	if varType, ok := rangeLoopVars[name]; ok {
		rustType = strings.TrimPrefix(varType, "&")
	} else if info := lookupVarInfo(name); info != nil && info.WrapLevel == WrapNone {
		rustType = strings.TrimPrefix(info.RustType, "&")
	}
	// A range variable can also hold the interface's cell, as a map[any]
	// key does.
	return strings.HasPrefix(rustType, "Box<dyn Any")
}

func writeBareAnyPayloadRef(out *strings.Builder, arg ast.Expr) bool {
	ident, ok := arg.(*ast.Ident)
	if !ok {
		return false
	}
	if isBareAnyPayloadVar(ident.Name) {
		out.WriteString(rustIdentForUseWithCapture(ident))
		out.WriteString(".as_ref()")
		return true
	}
	// The value a type switch's default case binds is the payload itself.
	if isBareAnyReferenceExpr(ident) {
		out.WriteString(rustIdentForUseWithCapture(ident))
		return true
	}
	return false
}

// Helper function to unwrap arguments for print statements
// writeMapDisplayForType writes the fmt form of the map whose handle
// writeHandle writes, for a map of type mapType: maps of arrays, of maps, of
// slices or of interface{} values, maps with array keys and the rest print
// as fmt prints them, whether printed directly or as a struct field.
func writeMapDisplayForType(out *strings.Builder, mapType types.Type, writeHandle func()) {
	if m, ok := types.Unalias(mapType).Underlying().(*types.Map); ok {
		NoteMapValueType(m.Elem())
	}
	if formatter, ok := mapArrayValueFormatter(mapType); ok {
		writeMapOfArraysDisplayWithKeys(out, formatter, writeHandle, mapArrayKeyFormat(mapType, "__k"))
		return
	}
	if mapValuesAreBasicMaps(mapType) {
		writeMapOfMapsDisplay(out, writeHandle, false)
		return
	}
	if innerSlices, ok := mapValuesAreMapsOfSlicesOrStructs(mapType); ok {
		writeMapOfMapsDisplay(out, writeHandle, innerSlices)
		return
	}
	if mapValuesAreAnySlices(mapType) {
		writeMapOfAnySlicesDisplay(out, writeHandle, mapArrayKeyFormat(mapType, "__k"))
		return
	}
	if mapKeysAreBasicArrays(mapType) {
		writeMapWithArrayKeysDisplayOf(out, mapType, writeHandle, mapValuesAreEmptyInterfaces(mapType))
		return
	}
	if nilText, ok := mapValuesAreSlicesOfMaps(mapType); ok {
		writeMapOfSlicesOfMapsDisplay(out, writeHandle, nilText)
		return
	}
	if mapValuesAreEmptyInterfaces(mapType) {
		// map[string]any: each value prints as format_any prints it.
		NeedFormatAnyMap()
		out.WriteString("format_any_map(&")
		writeHandle()
		out.WriteString(")")
		return
	}
	NeedFormatMap()
	TrackImport("Display")
	TrackImport("Ord")
	if m, ok := types.Unalias(mapType).Underlying().(*types.Map); ok {
		if ptr, ok := types.Unalias(m.Elem()).(*types.Pointer); ok && !isConcreteGoErrorValue(ptr) {
			if textFn, ok := pointerOnlyStringTextFn(ptr); ok {
				// A map of pointers whose element type's String has a
				// pointer receiver: each value prints through String,
				// from a copy of the pointee, though the element's
				// Display prints its value (#467). The entries are copied
				// out first, as format_map copies them.
				// The handle is bound first, by reference: a package-level
				// map's is a clone, which the guard can't outlive, and a
				// field's is a place, which can't be moved out of.
				out.WriteString("{ let __map_items: Option<Vec<(_, _)>> = { let __map_holder = &(")
				writeHandle()
				out.WriteString("); let __map_guard = __map_holder")
				WriteBorrowMethod(out, false)
				out.WriteString("; __map_guard.as_ref().map(|__m| __m.iter().map(|(__k, __v)| (__k.clone(), __v.clone())).collect()) }; match __map_items { Some(__items) => format!(\"map[{}]\", __items.iter().map(|(__k, __v)| { let __value = (*__v")
				WriteBorrowMethod(out, false)
				out.WriteString(").clone(); format!(\"{}:{}\", go_display_value(__k), match __value.as_ref() { Some(__val) => " + textFn + "(__val), None => \"<nil>\".to_string() }) }).collect::<Vec<_>>().join(\" \")), None => \"map[]\".to_string() } }")
				return
			}
		}
	}
	if mapValuesAreSlices(mapType) {
		// A nil slice value prints as [].
		out.WriteString("format_map_nil(&")
		writeHandle()
		out.WriteString(", \"[]\")")
		return
	}
	if m, ok := types.Unalias(mapType).Underlying().(*types.Map); ok {
		if _, valuesAreMaps := types.Unalias(m.Elem()).Underlying().(*types.Map); valuesAreMaps {
			// A nil map value of a defined map type prints as map[].
			out.WriteString("format_map_nil(&")
			writeHandle()
			out.WriteString(", \"map[]\")")
			return
		}
	}
	out.WriteString("format_map(&")
	writeHandle()
	out.WriteString(")")
}

// mapDisplayHasOwnForm reports whether writeMapDisplayForType prints a map
// of type mapType with a form of its own, rather than with format_map, which
// needs keys and values that implement Display.
func mapDisplayHasOwnForm(mapType types.Type) bool {
	// A map of a type parameter's type has no Display of its own to print
	// it with, and a map with array keys prints values that are Display or
	// interface{} values.
	if typeContainsTypeParam(mapType) {
		return false
	}
	if mapKeysAreBasicArrays(mapType) {
		if _, ok := mapArrayValueFormatter(mapType); !ok && !mapValuesAreEmptyInterfaces(mapType) {
			if m, ok := types.Unalias(mapType).Underlying().(*types.Map); !ok || !mapValueTypeDisplayable(m.Elem()) {
				return false
			}
		}
	}
	if _, ok := mapArrayValueFormatter(mapType); ok {
		return true
	}
	if _, ok := mapValuesAreMapsOfSlicesOrStructs(mapType); ok {
		return true
	}
	if mapValuesAreBasicMaps(mapType) || mapKeysAreBasicArrays(mapType) || mapValuesAreEmptyInterfaces(mapType) {
		return true
	}
	if _, ok := mapValuesAreSlicesOfMaps(mapType); ok {
		return true
	}
	if mapValuesAreAnySlices(mapType) {
		return true
	}
	// A map of pointers whose type's String has a pointer receiver prints
	// each value through String, which format_map's Display doesn't (#467).
	if m, ok := types.Unalias(mapType).Underlying().(*types.Map); ok {
		if ptr, ok := types.Unalias(m.Elem()).(*types.Pointer); ok && !isConcreteGoErrorValue(ptr) {
			if _, ok := pointerOnlyStringTextFn(ptr); ok {
				return true
			}
		}
	}
	if m, ok := types.Unalias(mapType).Underlying().(*types.Map); ok {
		if slice, ok := types.Unalias(m.Elem()).Underlying().(*types.Slice); ok {
			return anyFormatElemImplementsDisplay(slice.Elem())
		}
		// A map of a defined map type prints a nil value as map[].
		if named, ok := types.Unalias(m.Elem()).(*types.Named); ok {
			if _, ok := named.Underlying().(*types.Map); ok {
				return namedCollectionHasGeneratedDisplay(named)
			}
		}
	}
	return false
}

func transpilePrintArg(out *strings.Builder, arg ast.Expr) {
	if writeComplexPrintArg(out, arg) {
		return
	}
	if isEmptyInterfaceValueExpr(arg) {
		writeFormatAnyPrintArg(out, arg)
		return
	}
	// `fmt.Println(Monday)` prints through Weekday's String method.
	if typeInfo := GetTypeInfo(); typeInfo != nil && typeHasGoStringMethod(typeInfo.GetType(arg)) && writeNamedIntegerConstNewtypeValue(out, arg) {
		return
	}
	if writeNamedIntegerArithmeticPrintValue(out, arg) {
		return
	}

	// Type-based printing using TypeInfo
	typeInfo := GetTypeInfo()
	if typeInfo != nil && typeInfo.GetType(arg) != nil {
		argType := typeInfo.GetType(arg)
		if writeGoErrorFormatArg(out, arg, argType) {
			return
		}
		if _, isChan := types.Unalias(argType).Underlying().(*types.Chan); isChan {
			// fmt prints a channel as its address, and a nil one as <nil>.
			// GoChannel has no Display: the channel is compared with the
			// nil channel and its handle's address printed.
			out.WriteString("{ let __chan = (")
			writeChannelExpression(out, arg)
			out.WriteString(").clone(); if __chan == Default::default() { \"<nil>\".to_string() } else { format!(\"{:p}\", &__chan as *const _) } }")
			return
		}
		if call, ok := arg.(*ast.CallExpr); ok && typeInfo.IsTypeConversion(call) && !typeConversionEmitsWrappedValue(call) {
			TranspileExpression(out, arg)
			return
		}

		// Check if it's any kind of interface
		if intf, ok := argType.Underlying().(*types.Interface); ok {
			// Special case for error type - use Display not Debug
			if named, ok := argType.(*types.Named); ok {
				if named.Obj().Name() == "error" && named.Obj().Pkg() == nil {
					// It's the builtin error type - use Display formatting
					if ident, ok := arg.(*ast.Ident); ok {
						out.WriteString("format!(\"{}\", (*")
						out.WriteString(rustIdentForUseWithCapture(ident))
						WriteBorrowMethod(out, false)
						out.WriteString(".as_ref().unwrap()))")
					} else {
						// Complex expression
						out.WriteString("format!(\"{}\", (*(")
						TranspileExpression(out, arg)
						out.WriteString(")")
						WriteBorrowMethod(out, false)
						out.WriteString(".as_ref().unwrap()))")
					}
					return
				}
			}

			if intf.NumMethods() == 0 {
				// It's interface{} - use format_any helper
				writeFormatAnyPrintArg(out, arg)
			} else {
				// It's a named interface - use Display formatting
				// Check if it's a bare interface param (&dyn Trait) - use directly
				// A value held in one of the program's interfaces prints
				// through `__go_print`, which prints a *T as Go does.
				ifacePrint := func(recv string) string {
					if call, ok := goPrintCall(argType, recv+".as_ref()", recv+".as_ref()", printArgPlusV); ok {
						return call
					}
					return "format!(\"{}\", " + recv + ")"
				}
				if ident, ok := arg.(*ast.Ident); ok && isVarBare(ident.Name) && !rangeVarHoldsWrappedCell(ident) {
					// Interface parameter is already &dyn Trait with Display supertrait
					if call, ok := goPrintCall(argType, RustIdentForUse(ident), RustIdentForUse(ident), printArgPlusV); ok {
						out.WriteString(call)
					} else {
						out.WriteString(RustIdentForUse(ident))
					}
				} else {
					// This will use the Display impl of the concrete type.
					// A variable or field holding a nil interface value
					// prints <nil>.
					if ident, ok := arg.(*ast.Ident); ok {
						out.WriteString("match ")
						out.WriteString(RustIdentForUse(ident))
						WriteBorrowMethod(out, false)
						out.WriteString(".as_ref() { Some(__iface) => " + ifacePrint("__iface") + ", None => \"<nil>\".to_string() }")
						return
					}
					if _, ok := arg.(*ast.SelectorExpr); ok {
						out.WriteString("match ")
						TranspileExpressionContext(out, arg, LValue)
						WriteBorrowMethod(out, false)
						out.WriteString(".as_ref() { Some(__iface) => " + ifacePrint("__iface") + ", None => \"<nil>\".to_string() }")
						return
					}
					if assertion, ok := arg.(*ast.TypeAssertExpr); ok && isFmtStringerAssertion(assertion) {
						// x.(fmt.Stringer) yields the bare fmt_Stringer.
						out.WriteString("format!(\"{}\", ")
						TranspileExpression(out, arg)
						out.WriteString(")")
					} else {
						// Complex expression
						var recv strings.Builder
						recv.WriteString("(*(")
						TranspileExpression(&recv, arg)
						recv.WriteString(")")
						WriteBorrowMethod(&recv, false)
						recv.WriteString(".as_ref().unwrap())")
						if call, ok := goPrintCall(argType, recv.String(), recv.String()+".as_ref()", printArgPlusV); ok {
							out.WriteString(call)
						} else {
							out.WriteString("format!(\"{}\", " + recv.String() + ")")
						}
					}
				}
			}
			return
		}

		if (typeInfo.IsMap(arg) || typeInfo.IsSlice(arg) || typeInfo.IsArray(arg)) && writeNamedCollectionStringerPrintArg(out, arg, argType) {
			return
		}
		if typeInfo.IsMap(arg) {
			writeHandle := func() {
				if _, _, named := namedMapTypeForExpr(arg); named && !isReceiveExpr(arg) && (!isExpressionResultBare(arg) || namedMapExprIsElementValue(arg)) && writeNamedMapInnerHandleClone(out, arg) {
					// A value of a defined map type is its newtype: the map's
					// handle is inside it.
				} else if ident, ok := arg.(*ast.Ident); ok {
					writeCollectionFormatHandleIdent(out, ident)
				} else if writeAnyHandleAssertionHandle(out, arg) {
					// A map asserted out of an interface: the handle it holds.
				} else if isStructFieldSelection(arg) {
					// The field's cell, which format_map takes; reading the
					// field gives the map inside it.
					TranspileExpressionContext(out, arg, LValue)
				} else if _, _, named := namedMapTypeForExpr(arg); named && isReceiveExpr(arg) {
					// A received named map is its newtype, which holds the
					// map's handle (DEV-220).
					out.WriteString("(")
					TranspileExpression(out, arg)
					out.WriteString(").0")
				} else if unary, ok := arg.(*ast.UnaryExpr); ok && unary.Op == token.ARROW && isExpressionResultBare(arg) {
					// A received map is bare: give format_map a handle.
					WriteWrapperPrefix(out)
					TranspileExpression(out, arg)
					WriteWrapperSuffix(out)
				} else {
					TranspileExpression(out, arg)
				}
			}
			writeMapDisplayForType(out, argType, writeHandle)
			return
		} else if typeInfo.IsSlice(arg) || typeInfo.IsArray(arg) {
			if writeNilSliceFieldPrintArg(out, arg) {
				return
			}
			if writeNamedSlicePrintArg(out, arg, argType) {
				return
			}
			if writeNamedArrayPrintArg(out, arg, argType) {
				return
			}
			if writeNestedBasicSlicePrintArg(out, arg, argType) {
				return
			}
			if writeNestedAnySlicePrintArg(out, arg, argType) {
				return
			}
			if writeNestedStructArrayPrintArg(out, arg, argType) {
				return
			}
			// Check if it's a slice of interface{}
			elemType := typeInfo.GetSliceElemType(arg)
			if elemType != nil {
				if intf, ok := elemType.Underlying().(*types.Interface); ok && intf.NumMethods() == 0 {
					// It's []interface{} - use format_any_slice
					NeedFormatAnySlice()
					TrackImport("Any")
					out.WriteString("format_any_slice(&")
					writeAnySliceHandleArg(out, arg)
					out.WriteString(")")
					return
				}
			}
			if writeAnyArrayPrintArg(out, arg, argType, typeInfo.GetArrayOrSliceElemType(arg)) {
				return
			}
			if writeSliceOfMapsPrintArg(out, arg, typeInfo.GetArrayOrSliceElemType(arg)) {
				return
			}
			// Regular slice - use format_slice
			NeedFormatSlice()
			TrackImport("Display")
			elemType = typeInfo.GetArrayOrSliceElemType(arg)
			if _, isLocalNamedInterface := transpiledNamedInterfaceTypeNameFromTypes(elemType); isLocalNamedInterface {
				// Local named interface slice elements are wrapped as
				// Rc<RefCell<Option<Box<dyn Trait>>>>; use the wrapped stringer
				// helper since named interfaces always carry Display via their
				// trait bound.
				NeedFormatSliceWrappedStringer()
				writeFormatSliceCall(out, arg, "format_slice_wrapped_stringer", "format_slice_wrapped_stringer_values")
				return
			}
			if isGoErrorType(elemType) {
				// Each element is an error's cell, which holds nothing for
				// a nil error: [a <nil>].
				NeedFormatSliceWrappedStringer()
				writeFormatSliceCall(out, arg, "format_slice_wrapped_stringer", "format_slice_wrapped_stringer_values")
				return
			}
			if isPointerType(elemType) {
				if ptr, ok := types.Unalias(elemType).(*types.Pointer); ok && typeHasGoStringMethod(elemType) && !isConcreteGoErrorValue(elemType) {
					if textFn, ok := pointerOnlyStringTextFn(ptr); ok {
						// T's Display prints its value; *T prints
						// through String (#467).
						NeedFormatSliceWrappedStringer()
						writeFormatSliceCallWith(out, arg, "format_slice_wrapped_text", "format_slice_wrapped_text_values", textFn)
						return
					}
				}
				if typeHasGoStringMethod(elemType) {
					NeedFormatSliceWrappedStringer()
					writeFormatSliceCall(out, arg, "format_slice_wrapped_stringer", "format_slice_wrapped_stringer_values")
				} else {
					NeedFormatSliceWrappedValues()
					writeFormatSliceCall(out, arg, "format_slice_wrapped", "format_slice_wrapped_values")
				}
				return
			}
			if ident, ok := arg.(*ast.Ident); ok {
				if varType, isRangeVar := rangeLoopVars[ident.Name]; isRangeVar && !isWrappedRangeVarType(varType) {
					// A range over a map of arrays gives each value's
					// cell, which prints as a variable's does, below.
					out.WriteString("format_slice_values(")
					// A row copied out of an array of arrays is the array
					// itself, not a reference to it.
					if strings.HasPrefix(varType, "[") {
						out.WriteString("&")
					}
					out.WriteString(RustIdentForUse(ident))
					out.WriteString(")")
					return
				}
				if printArgPlusV && sliceElemIsStructValue(argType) {
					// %+v asks each struct element for its field names.
					out.WriteString("{ let __plus_holder = ")
					writeCollectionFormatHandleIdent(out, ident)
					out.WriteString(".clone(); let __plus_guard = __plus_holder")
					WriteBorrowMethod(out, false)
					out.WriteString("; match __plus_guard.as_ref() { Some(__s) => format!(\"[{}]\", __s.iter().map(|__v| format!(\"{:#}\", __v)).collect::<Vec<_>>().join(\" \")), None => \"[]\".to_string() } }")
					return
				}
				out.WriteString("format_slice(&")
				writeCollectionFormatHandleIdent(out, ident)
				out.WriteString(")")
			} else if formatSliceArgumentIsBareValue(arg) {
				out.WriteString("format_slice_values(&")
				TranspileExpression(out, arg)
				out.WriteString(")")
			} else {
				out.WriteString("format_slice(&")
				if !writeAnyHandleAssertionHandle(out, arg) {
					TranspileExpression(out, arg)
				}
				out.WriteString(")")
			}
			return
		}
		if writeScalarPointerTextPrintArg(out, arg, argType) {
			return
		}
		if writePointerAddressPrintArg(out, arg, argType) {
			return
		}
		if writeGoPtrPointerPrintArg(out, arg, argType) {
			return
		}
		// Check if it's a pointer to a struct - Go prints "&{...}" for these
		if ptr, ok := argType.(*types.Pointer); ok {
			if _, ok := ptr.Elem().Underlying().(*types.Struct); ok {
				if ident, ok := arg.(*ast.Ident); ok && isCurrentReceiverIdent(ident) {
					// Avoid recursing into our own Display impl by formatting
					// the receiver as a pointer address.
					out.WriteString("format!(\"{:p}\", self)")
					return
				}
				if method := scalarPointerTextMethod(ptr); method != nil && nilAwarePrintMethod(method, arg) {
					// A String or Error written for a nil receiver prints
					// a nil pointer too, as fmt calls it: through its
					// nil-receiver helper, with the pointer.
					out.WriteString("{ let __pointer = ")
					writePointerHandleExpression(out, arg)
					out.WriteString("; let v = &__pointer; ")
					writeScalarPointerTextMethodCall(out, method)
					out.WriteString(" }")
					return
				}
				// The struct prints from a copy taken with the cell's
				// lock released, since its String or Error, or a field's,
				// can read it again through another pointer (#539).
				out.WriteString(printValueOrNilStart + "{ let __pointee = ")
				if ident, isIdent := arg.(*ast.Ident); !isIdent || !writeElemPtrPointeeOption(out, ident) {
					out.WriteString("(*")
					if globalIdent, ok := packageGlobalPointerIdent(arg); ok {
						// A package-level pointer's cell holds the pointer.
						writePackageGlobalPointerHandleClone(out, globalIdent)
					} else if isIdent {
						out.WriteString(RustIdentForUse(ident))
					} else if sel, ok := arg.(*ast.SelectorExpr); ok {
						writeSelectorHandleClone(out, sel)
					} else {
						TranspileExpression(out, arg)
					}
					WriteBorrowMethod(out, false)
					out.WriteString(").clone()")
				}
				text := "format!(\"" + pointerPrintFormat(ptr) + "\", __value)"
				if typeStringIsPointerOnly(ptr.Elem()) && !isConcreteGoErrorValue(ptr) {
					// T's Display prints its value; *T prints through
					// String (#467).
					text = "__value.__go_pointer_text()"
				}
				out.WriteString("; __pointee } { Some(__value) => " + text + ", None => \"<nil>\".to_string() }; __text }")
				return
			}
		}
		if ident, ok := arg.(*ast.Ident); ok && !isVarBare(ident.Name) {
			if writeCurrentReceiverValueClone(out, ident) {
				return
			}
			if obj := typeInfo.GetObject(ident); obj != nil {
				if _, isConst := obj.(*types.Const); isConst {
					TranspileExpression(out, arg)
					return
				}
			}
			if _, isRangeVar := rangeLoopVars[ident.Name]; !isRangeVar {
				if _, isLocalConst := localConstants[ident.Name]; !isLocalConst {
					if _, ok := argType.Underlying().(*types.Basic); ok {
						varName := RustIdentForUse(ident)
						if currentCaptureRenames != nil {
							if renamed, exists := currentCaptureRenames[ident.Name]; exists {
								varName = RustLocalIdent(renamed)
							}
						}
						out.WriteString("{ let __v = (*")
						out.WriteString(varName)
						WriteBorrowMethod(out, false)
						out.WriteString(".as_ref().unwrap()).clone(); __v }")
						return
					}
				}
			}
		}
		// Type is known but not a map, slice, or pointer-to-struct - fall through
	} else {
		if _, ok := arg.(*ast.BasicLit); ok {
			TranspileExpression(out, arg)
			return
		}
		if writeTrackedRangeSlicePrintArg(out, arg) {
			return
		}
		if writeNoTypeInfoPrintArg(out, arg) {
			return
		}
		// Type info not available - add error comment
		out.WriteString("/* ERROR: Type information not available for print argument */ ")
	}

	// Check if this is a field access on self (already wrapped)
	if sel, ok := arg.(*ast.SelectorExpr); ok {
		if ident, ok := sel.X.(*ast.Ident); ok && isCurrentReceiverIdent(ident) {
			// self.field - need to unwrap for display, resolving promoted fields
			receiverName := currentReceiverRustName()
			fieldInfo := resolveFieldAccess(currentReceiverType, sel.Sel.Name)
			if fieldInfo.IsPromoted && len(fieldInfo.EmbeddedPath) > 0 {
				// Promoted field - traverse through embedded structs
				out.WriteString("(*")
				out.WriteString(receiverName)
				out.WriteString(".")
				out.WriteString(ToSnakeCase(fieldInfo.EmbeddedPath[0]))
				WriteBorrowMethod(out, false)
				out.WriteString(".as_ref().unwrap()")
				for i := 1; i < len(fieldInfo.EmbeddedPath); i++ {
					out.WriteString(".")
					out.WriteString(ToSnakeCase(fieldInfo.EmbeddedPath[i]))
					WriteBorrowMethod(out, false)
					out.WriteString(".as_ref().unwrap()")
				}
				out.WriteString(".")
				out.WriteString(fieldInfo.FieldName)
				WriteBorrowMethod(out, false)
				out.WriteString(".as_ref().unwrap())")
			} else {
				out.WriteString("(*")
				out.WriteString(receiverName)
				out.WriteString(".")
				out.WriteString(ToSnakeCase(sel.Sel.Name))
				WriteBorrowMethod(out, false)
				out.WriteString(".as_ref().unwrap())")
			}
			return
		}
	}
	// Check if this is a function call that returns a wrapped value
	if callExpr, ok := arg.(*ast.CallExpr); ok {
		// A function literal's result of a function-local struct type is
		// the struct itself (#594).
		if callReturnsBareScalar(callExpr) || callReturnsBareStructAlias(callExpr) {
			TranspileExpression(out, arg)
			return
		}
		// Check if it's a method call or user function call
		needsUnwrap := false

		// Check for method call
		if _, ok := callExpr.Fun.(*ast.SelectorExpr); ok {
			needsUnwrap = true
		} else if _, ok := callExpr.Fun.(*ast.Ident); ok && GetStdlibHandler(callExpr) == nil {
			// User function call (not stdlib)
			needsUnwrap = true
		} else if instantiatesGenericFunc(GetTypeInfo(), callExpr.Fun) && callHasOneResult(callExpr) {
			// f[int](x), pkg.F[int](x) or pkg.G[K, V](x): a generic
			// function returns its result in a cell.
			needsUnwrap = true
		} else if callCallsFuncValueExpression(callExpr) {
			// f()(), m[k]() or fs[i](): a func value returns its
			// result in a cell, as a function does.
			needsUnwrap = true
		}

		if needsUnwrap {
			// Method call or user function call - unwrap the result
			out.WriteString("(*")
			TranspileExpression(out, arg)
			WriteBorrowMethod(out, false)
			out.WriteString(".as_ref().unwrap())")
			return
		}
	}

	// For selector expressions (field access), TranspileExpression already handles unwrapping
	// in RValue context, so we don't need to add extra unwrapping here
	if _, ok := arg.(*ast.SelectorExpr); ok {
		TranspileExpression(out, arg)
		return
	}

	// Slice expressions (e.g. s[:]) emit wrapped values - unwrap for print.
	// A slice of a defined string type is its bare newtype.
	if _, ok := arg.(*ast.SliceExpr); ok && !isExpressionResultBare(arg) {
		out.WriteString("(*")
		TranspileExpression(out, arg)
		WriteBorrowMethod(out, false)
		out.WriteString(".as_ref().unwrap())")
		return
	}

	// For other cases, just use regular expression transpilation
	TranspileExpression(out, arg)
}

// writeScalarPointerTextPrintArg prints a pointer to a defined scalar or a
// named collection whose method set has String or Error, given to fmt
// itself, through the method, as format_any prints it from an interface
// (#540, #467).
// nilAwarePrintMethod reports whether fmt's text method of the pointer
// arg, a pointer to a struct of this package, is written for a nil
// receiver and has a helper that takes the pointer's cell. An array or
// slice element pointer has no cell of its own to pass.
func nilAwarePrintMethod(method *types.Func, arg ast.Expr) bool {
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.pkg == nil || method.Pkg() != typeInfo.pkg {
		return false
	}
	if !methodHasPointerReceiver(method) || !nilAwareMethodHelpers[methodOverrideKey(method)] {
		return false
	}
	if ident, ok := unwrapParens(arg).(*ast.Ident); ok && (isArrayElemPtrVar(ident.Name) || isSliceElemPtrVar(ident.Name) || isGoPtrVar(ident.Name)) {
		return false
	}
	_, isIdent := unwrapParens(arg).(*ast.Ident)
	// A pointer field, as n.Left of a tree's String, prints through the
	// helper too.
	return isIdent || isStructFieldSelection(arg)
}

// scalarPointerVariableHasCell reports whether arg is a variable holding a
// pointer to a number, a string or a bool as the cell it points to, which
// fmt prints as an address, or as <nil> for a nil one; reading the pointee
// panicked on nil. A pointer to an element has no cell of its own, and a
// GoPtr prints its address through writeGoPtrPointerPrintArg. A pointer
// held in a struct field, or in an element of a slice, an array or a map,
// is such a cell too: w.P, ps[0], m["k"].
func scalarPointerVariableHasCell(arg ast.Expr) bool {
	typeInfo := GetTypeInfo()
	switch e := unwrapParens(arg).(type) {
	case *ast.SelectorExpr:
		return isStructFieldSelection(e) && !generatedGoPtrFieldForSelector(e)
	case *ast.IndexExpr:
		if typeInfo == nil {
			return false
		}
		if _, isGoPtrSlice := sliceElemPtrSliceCandidateForExpr(e.X); isGoPtrSlice {
			return false
		}
		container := typeInfo.GetType(e.X)
		if container == nil {
			return false
		}
		switch types.Unalias(container).Underlying().(type) {
		case *types.Slice, *types.Array, *types.Map:
			return true
		}
		return false
	}
	ident, ok := unwrapParens(arg).(*ast.Ident)
	if !ok || ident.Name == "nil" {
		return false
	}
	if isArrayElemPtrVar(ident.Name) || isSliceElemPtrVar(ident.Name) || isGoPtrVar(ident.Name) {
		return false
	}
	if typeInfo == nil || typeInfo.info == nil {
		return false
	}
	_, isVar := typeInfo.info.Uses[ident].(*types.Var)
	return isVar
}

func writeScalarPointerTextPrintArg(out *strings.Builder, arg ast.Expr, argType types.Type) bool {
	ptr, ok := types.Unalias(argType).(*types.Pointer)
	if !ok {
		return false
	}
	arm, ok := anyFormatScalarPointerArm(ptr)
	if !ok && anyFormatTypeIsLocalNamedCollection(ptr.Elem()) {
		// A pointer to a named slice, array or map with String or Error
		// prints through it too (#467).
		arm, ok = anyFormatArmForType(ptr)
	}
	if !ok {
		return false
	}
	if !arm.text && !scalarPointerVariableHasCell(arg) {
		return false
	}
	out.WriteString("{ let __pointer = ")
	writePointerHandleExpression(out, arg)
	out.WriteString("; let v = &__pointer; ")
	out.WriteString(arm.expr)
	out.WriteString(" }")
	return true
}

func writePointerAddressPrintArg(out *strings.Builder, arg ast.Expr, argType types.Type) bool {
	if !isPointerToPointerType(argType) {
		return false
	}
	unary, ok := unwrapParens(arg).(*ast.UnaryExpr)
	if !ok || unary.Op != token.AND {
		return false
	}
	ident, ok := unwrapParens(unary.X).(*ast.Ident)
	if !ok || ident.Name == "_" || ident.Name == "nil" {
		return false
	}
	if isGoPtrVar(ident.Name) {
		out.WriteString("format!(\"0x{:x}\", &")
		out.WriteString(rustIdentForUseWithCapture(ident))
		out.WriteString(" as *const _ as usize)")
		return true
	}
	trackWrapperImports()
	out.WriteString("format!(\"0x{:x}\", ")
	out.WriteString(GetOuterWrapperType())
	out.WriteString("::as_ptr(&")
	out.WriteString(rustIdentForUseWithCapture(ident))
	out.WriteString(") as usize)")
	return true
}

func isPointerToPointerType(typ types.Type) bool {
	ptr, ok := types.Unalias(typ).Underlying().(*types.Pointer)
	if !ok {
		return false
	}
	_, ok = types.Unalias(ptr.Elem()).Underlying().(*types.Pointer)
	return ok
}

func writeGoPtrPointerPrintArg(out *strings.Builder, arg ast.Expr, argType types.Type) bool {
	if !isPointerType(argType) {
		return false
	}
	if !writeGoPtrPointerPrintAddressValue(out, arg) {
		return false
	}
	return true
}

func writeGoPtrPointerPrintAddressValue(out *strings.Builder, arg ast.Expr) bool {
	switch e := unwrapParens(arg).(type) {
	case *ast.Ident:
		if !isGoPtrVar(e.Name) {
			return false
		}
		out.WriteString(`format!("0x{:x}", `)
		out.WriteString(rustIdentForUseWithCapture(e))
		out.WriteString(".addr())")
		return true
	case *ast.CallExpr:
		if _, ok := goPtrResultInfoForCall(e, 0); !ok {
			return false
		}
		out.WriteString(`{ let __ptr = `)
		TranspileExpression(out, e)
		out.WriteString(`; format!("0x{:x}", __ptr.addr()) }`)
		return true
	case *ast.StarExpr:
		if _, ok := goPtrSlotDerefResultInfo(e); !ok {
			return false
		}
		out.WriteString(`{ let __ptr = `)
		if !writeGoPtrSlotDerefRead(out, e) {
			return false
		}
		out.WriteString(`; format!("0x{:x}", __ptr.addr()) }`)
		return true
	case *ast.SelectorExpr:
		if !generatedGoPtrFieldForSelector(e) {
			return false
		}
		out.WriteString(`{ let __ptr = `)
		writeGeneratedGoPtrFieldHandleClone(out, e)
		out.WriteString(`; format!("0x{:x}", __ptr.addr()) }`)
		return true
	}
	return false
}

func writeGoErrorFormatArg(out *strings.Builder, arg ast.Expr, argType types.Type) bool {
	if !isGoErrorType(argType) {
		return false
	}
	out.WriteString(printValueOrNilStart)
	if isReceiveExpr(arg) {
		// A channel holds its errors bare: <-errc is the error itself,
		// with no cell to lock.
		out.WriteString("(")
		TranspileExpression(out, arg)
		out.WriteString(").as_ref() { Some(__value) => format!(\"{}\", __value), None => \"<nil>\".to_string() }; __text }")
		return true
	}
	if ident, ok := arg.(*ast.Ident); ok {
		out.WriteString(rustIdentForUseWithCapture(ident))
	} else {
		TranspileExpressionContext(out, arg, LValue)
	}
	writePrintValueOrNil(out, "{}")
	return true
}

// writePrintValueOrNil finishes the printing of a handle that may hold nil:
// an error or a pointer. The value prints with format, and nil prints as
// <nil>, which is what Go prints for either. The caller has written
// printValueOrNilStart and the handle.
//
// The match is a statement of its own so that the handle is released before
// the next argument of the print call is evaluated. Two arguments may be the
// same handle, and a locked handle cannot be taken twice.
func writePrintValueOrNil(out *strings.Builder, format string) {
	WriteBorrowMethod(out, false)
	out.WriteString(".as_ref() { Some(__value) => format!(\"")
	out.WriteString(format)
	out.WriteString("\", __value), None => \"<nil>\".to_string() }; __text }")
}

const printValueOrNilStart = "{ let __text = match "

// pointerPrintFormat is how fmt prints a pointer to a struct that is not nil.
// A pointer whose type has a String or Error method prints through the
// method, and the pointee's Display calls it. Any other prints as & and the
// struct.
func pointerPrintFormat(ptr *types.Pointer) string {
	if typeHasGoStringMethod(ptr) || isConcreteGoErrorValue(ptr) {
		return "{}"
	}
	if printArgPlusV {
		return "&{:#}"
	}
	return "&{}"
}

func sliceElemIsStructValue(typ types.Type) bool {
	if typ == nil {
		return false
	}
	slice, ok := types.Unalias(typ).Underlying().(*types.Slice)
	if !ok {
		return false
	}
	_, ok = types.Unalias(slice.Elem()).Underlying().(*types.Struct)
	return ok && !typeHasGoStringMethod(slice.Elem())
}

// printArgPlusV is true while the argument of a %+v verb is written.
var printArgPlusV bool

func withPrintArgPlusV(plusV bool, write func()) {
	saved := printArgPlusV
	printArgPlusV = plusV
	defer func() { printArgPlusV = saved }()
	write()
}

// printArgVerb is the verb of the Printf argument being written, with '#'
// for %#v, or 0 outside Printf, where every operand prints as %v does.
var printArgVerb byte

func withPrintArgPlusVVerb(plusV bool, verb byte, write func()) {
	saved := printArgVerb
	printArgVerb = verb
	defer func() { printArgVerb = saved }()
	withPrintArgPlusV(plusV, write)
}

// printArgUsesStringMethod reports whether the verb of the argument being
// written prints a value through its String method: %v (not %#v) and %s,
// and every operand of Print, Println and Sprint.
func printArgUsesStringMethod() bool {
	return printArgVerb == 0 || printArgVerb == 'v' || printArgVerb == 's'
}

// formatArgVerbs returns the verb of each argument of a literal format,
// counted as formatPlusVArgIndices counts them; %#v is '#'.
func formatArgVerbs(format string) map[int]byte {
	verbs := map[int]byte{}
	argIndex := 0
	for i := 0; i < len(format); i++ {
		if format[i] != '%' {
			continue
		}
		if i+1 < len(format) && format[i+1] == '%' {
			i++
			continue
		}
		sharp := false
		j := i + 1
		for j < len(format) && strings.IndexByte("+-# 0123456789.", format[j]) >= 0 {
			if format[j] == '#' {
				sharp = true
			}
			j++
		}
		if j >= len(format) {
			break
		}
		verb := format[j]
		if sharp && verb == 'v' {
			verb = '#'
		}
		verbs[argIndex] = verb
		argIndex++
		i = j
	}
	return verbs
}

// formatPlusVArgIndices returns the arguments of a literal format that a
// %+v verb formats, counted as convertFormatStringWithSkips counts them.
func formatPlusVArgIndices(format string) map[int]bool {
	indices := map[int]bool{}
	argIndex := 0
	for i := 0; i < len(format); i++ {
		if format[i] != '%' {
			continue
		}
		if i+1 < len(format) && format[i+1] == '%' {
			i++
			continue
		}
		plus := false
		j := i + 1
		for j < len(format) && strings.IndexByte("+-# 0123456789.", format[j]) >= 0 {
			if format[j] == '+' {
				plus = true
			}
			j++
		}
		if j >= len(format) {
			break
		}
		if plus && format[j] == 'v' {
			indices[argIndex] = true
		}
		argIndex++
		i = j
	}
	return indices
}

// convertFormatStringWithSkips converts Go format verbs to Rust format strings
// Returns: (format_string, skipIndices, charIndices, typeNameIndices, unicodeIndices, pointerIndices, hexFormats, stringIndices)
func convertFormatStringWithSkips(goFormat string) (string, []int, []int, []int, []int, []int, map[int]string, []int) {
	var skipIndices []int
	// stringIndices are the arguments of %s: a []byte prints as its text.
	var stringIndices []int
	var typeNameIndices []int
	var unicodeIndices []int
	var pointerIndices []int
	hexFormats := make(map[int]string)
	format := goFormat
	quoted := false
	if unquoted, err := strconv.Unquote(goFormat); err == nil {
		format = unquoted
		quoted = true
	}

	// First, escape any literal curly braces that aren't part of Go format verbs
	// We need to do this before converting format verbs
	// Use placeholders to avoid double-escaping
	format = strings.ReplaceAll(format, "{", "__OPEN_BRACE__")
	format = strings.ReplaceAll(format, "}", "__CLOSE_BRACE__")

	// Track which arguments correspond to which verbs
	argIndex := 0
	var charIndices []int
	result := strings.Builder{}
	i := 0
	for i < len(format) {
		if i < len(format)-1 && format[i] == '%' {
			if format[i+1] == '%' {
				// Literal percent
				result.WriteString("%")
				i += 2
			} else if format[i+1] == 'T' {
				// %T - print Go type name of the argument
				typeNameIndices = append(typeNameIndices, argIndex)
				result.WriteString("{}")
				argIndex++
				i += 2
			} else if format[i+1] == '+' && i+2 < len(format) {
				if format[i+2] == '.' {
					j := i + 3
					for j < len(format) && format[j] >= '0' && format[j] <= '9' {
						j++
					}
					if j < len(format) && (format[j] == 'f' || format[j] == 'g') {
						precision := format[i+3 : j]
						result.WriteString("{:+.")
						result.WriteString(precision)
						result.WriteString("}")
						argIndex++
						i = j + 1
						continue
					}
				}
				switch format[i+2] {
				case 'd', 'f', 'g':
					result.WriteString("{:+}")
					argIndex++
					i += 3
				case 'v':
					// The alternate flag is how a struct's Display is asked
					// for field names. Display of a number or a string
					// ignores it, and %+v prints those as %v does.
					result.WriteString("{:#}")
					argIndex++
					i += 3
				default:
					// Unknown flagged format, keep as-is
					result.WriteByte(format[i])
					result.WriteByte(format[i+1])
					i += 2
				}
			} else if format[i+1] == '#' && i+2 < len(format) {
				switch format[i+2] {
				case 'x', 'X':
					result.WriteString("{}")
					hexFormats[argIndex] = "#" + string(format[i+2])
					argIndex++
					i += 3
				case 'v':
					result.WriteString("{:?}")
					argIndex++
					i += 3
				case 'U':
					// %#U adds the character literal in single quotes after the
					// code point; approximate with the same U+XXXX form for now.
					result.WriteString("U+{:04X}")
					unicodeIndices = append(unicodeIndices, argIndex)
					argIndex++
					i += 3
				default:
					// Unknown flagged format, keep as-is
					result.WriteByte(format[i])
					result.WriteByte(format[i+1])
					i += 2
				}
			} else if format[i+1] == '.' {
				// Handle precision format like %.10f, %.2d, etc.
				j := i + 2
				// Find the digits
				for j < len(format) && format[j] >= '0' && format[j] <= '9' {
					j++
				}
				if j < len(format) && (format[j] == 'f' || format[j] == 'g' || format[j] == 'd' || format[j] == 's') {
					if format[j] == 's' {
						stringIndices = append(stringIndices, argIndex)
					}
					precision := format[i+2 : j]
					result.WriteString("{:.")
					result.WriteString(precision)
					result.WriteString("}")
					argIndex++
					i = j + 1
				} else {
					// Unknown format, keep as-is
					result.WriteByte(format[i])
					i++
				}
			} else {
				j := i + 1
				leftAlign := false
				zeroPad := false
				if j < len(format) && format[j] == '-' {
					leftAlign = true
					j++
				}
				if j < len(format) && format[j] == '0' {
					zeroPad = true
					j++
				}
				widthStart := j
				for j < len(format) && format[j] >= '0' && format[j] <= '9' {
					j++
				}
				if j < len(format) && j > widthStart {
					width := format[widthStart:j]
					switch format[j] {
					case 's':
						stringIndices = append(stringIndices, argIndex)
						if leftAlign {
							result.WriteString("{:<")
						} else {
							result.WriteString("{:>")
						}
						result.WriteString(width)
						result.WriteString("}")
						argIndex++
						i = j + 1
						continue
					case 'x', 'X':
						result.WriteString("{}")
						spec := ""
						if zeroPad {
							spec += "0"
						}
						spec += width
						spec += string(format[j])
						hexFormats[argIndex] = spec
						argIndex++
						i = j + 1
						continue
					case 'd', 'f':
						result.WriteString("{:")
						if leftAlign {
							result.WriteString("<")
						}
						if zeroPad {
							result.WriteString("0")
						}
						result.WriteString(width)
						if format[j] == 'f' {
							result.WriteString(".6")
						}
						result.WriteString("}")
						argIndex++
						i = j + 1
						continue
					}
				}

				// Handle single-char format verbs
				switch format[i+1] {
				case 'd', 'g', 's', 'v', 't', 'w':
					if format[i+1] == 's' {
						stringIndices = append(stringIndices, argIndex)
					}
					result.WriteString("{}")
					argIndex++
				case 'p':
					result.WriteString("{:p}")
					pointerIndices = append(pointerIndices, argIndex)
					argIndex++
				case 'q':
					result.WriteString("{:?}")
					argIndex++
				case 'f':
					// Go's %f defaults to 6 decimal places
					result.WriteString("{:.6}")
					argIndex++
				case 'x':
					result.WriteString("{}")
					hexFormats[argIndex] = "x"
					argIndex++
				case 'X':
					result.WriteString("{}")
					hexFormats[argIndex] = "X"
					argIndex++
				case 'c':
					result.WriteString("{}")
					charIndices = append(charIndices, argIndex)
					argIndex++
				case 'b':
					result.WriteString("{:b}")
					argIndex++
				case 'U':
					result.WriteString("U+{:04X}")
					unicodeIndices = append(unicodeIndices, argIndex)
					argIndex++
				default:
					// Unknown verb, keep as-is
					result.WriteByte(format[i])
					result.WriteByte(format[i+1])
				}
				i += 2
			}
		} else {
			result.WriteByte(format[i])
			i++
		}
	}

	// Now escape the literal braces that were in the original string
	finalFormat := result.String()
	finalFormat = strings.ReplaceAll(finalFormat, "__OPEN_BRACE__", "{{")
	finalFormat = strings.ReplaceAll(finalFormat, "__CLOSE_BRACE__", "}}")
	if quoted {
		finalFormat = strconv.Quote(finalFormat)
	}

	return finalFormat, skipIndices, charIndices, typeNameIndices, unicodeIndices, pointerIndices, hexFormats, stringIndices
}

// convertFormatString converts Go format strings to Rust format strings
func convertFormatString(goFormat string) string {
	converted, _, _, _, _, _, _, _ := convertFormatStringWithSkips(goFormat)
	return converted
}

func formatIndexMatches(indices []int, argIndex int) bool {
	for _, idx := range indices {
		if idx == argIndex {
			return true
		}
	}
	return false
}

func transpileFormatPointerArg(out *strings.Builder, arg ast.Expr) {
	if ident, ok := arg.(*ast.Ident); ok && ident.Name == "nil" {
		out.WriteString("std::ptr::null::<()>()")
		return
	}

	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		out.WriteString("unimplemented!(\"type info required for %p format argument\")")
		return
	}
	argType := typeInfo.GetType(arg)
	if argType == nil {
		out.WriteString("unimplemented!(\"type info required for %p format argument\")")
		return
	}

	if ident, ok := arg.(*ast.Ident); ok {
		if isCurrentReceiverIdent(ident) {
			out.WriteString("self")
			return
		}
	}
	if isBareLocalInterfaceValue(arg) {
		TranspileExpression(out, arg)
		return
	}

	switch types.Unalias(argType).Underlying().(type) {
	case *types.Pointer, *types.Interface, *types.Slice, *types.Map, *types.Chan, *types.Signature:
		if NeedsConcurrentWrapper() {
			TrackImport("Arc")
			out.WriteString("Arc::as_ptr(&")
		} else {
			TrackImport("Rc")
			out.WriteString("Rc::as_ptr(&")
		}
		TranspileExpressionContext(out, arg, LValue)
		out.WriteString(")")
	default:
		out.WriteString("unimplemented!(\"unsupported %p format argument type\")")
	}
}

// hexArgIsByteSliceVariable reports whether arg, printed with %x, is a []byte
// variable or field, which may be nil.
func hexArgIsByteSliceVariable(typeInfo *TypeInfo, arg ast.Expr) bool {
	switch unwrapParens(arg).(type) {
	case *ast.Ident, *ast.SelectorExpr:
	default:
		return false
	}
	typ := typeInfo.GetType(arg)
	if typ == nil || isNamedSliceExpression(arg) {
		return false
	}
	slice, ok := types.Unalias(typ).(*types.Slice)
	return ok && isByteType(slice.Elem())
}

func transpilePrintHexArg(out *strings.Builder, arg ast.Expr, formatSpec string) {
	upper := strings.Contains(formatSpec, "X")
	typeInfo := GetTypeInfo()
	if typeInfo != nil && (typeInfo.IsSlice(arg) || typeInfo.IsArray(arg) || typeInfo.IsMap(arg)) && typeHasGoStringMethod(typeInfo.GetType(arg)) {
		if _, isNamed := types.Unalias(typeInfo.GetType(arg)).(*types.Named); isNamed {
			// %x of a value with a String method is %x of its text
			// (DEV-234).
			NeedHexFormat()
			TrackImport("Display")
			out.WriteString("go_format_hex_bytes(format!(\"{}\", ")
			writeUnwrappedForFormat(out, arg)
			out.WriteString(").as_bytes()")
			if upper {
				out.WriteString(", true)")
			} else {
				out.WriteString(", false)")
			}
			return
		}
	}
	if typeInfo != nil && hexArgIsByteSliceVariable(typeInfo, arg) {
		// A nil slice is no bytes, and a field is read through its cell.
		NeedHexFormat()
		out.WriteString("go_format_hex_bytes(&")
		writeUnwrappedSliceCloneOrEmpty(out, arg)
		if upper {
			out.WriteString(", true)")
		} else {
			out.WriteString(", false)")
		}
		return
	}
	if typeInfo != nil && typeInfo.IsByteSliceOrArray(arg) {
		NeedHexFormat()
		out.WriteString("go_format_hex_bytes(")
		writeBorrowedWrappedStdlibArg(out, arg)
		if upper {
			out.WriteString(", true)")
		} else {
			out.WriteString(", false)")
		}
		return
	}

	if typeInfo != nil && typeInfo.IsString(arg) {
		NeedHexFormat()
		out.WriteString("go_format_hex_bytes(")
		if lit, ok := arg.(*ast.BasicLit); ok && lit.Kind == token.STRING {
			TranspileExpression(out, lit)
			out.WriteString(".as_bytes()")
		} else {
			out.WriteString("(*")
			TranspileExpressionContext(out, arg, LValue)
			WriteBorrowMethod(out, false)
			out.WriteString(".as_ref().unwrap()).as_bytes()")
		}
		if upper {
			out.WriteString(", true)")
		} else {
			out.WriteString(", false)")
		}
		return
	}
	if typeInfo != nil && isNamedIntegerType(typeInfo.GetType(arg)) {
		var value strings.Builder
		if writeNamedIntegerPrimitiveExpression(&value, arg) {
			out.WriteString("format!(\"{:")
			out.WriteString(formatSpec)
			out.WriteString("}\", ")
			out.WriteString(value.String())
			out.WriteString(")")
			return
		}
	}

	out.WriteString("format!(\"{:")
	out.WriteString(formatSpec)
	out.WriteString("}\", ")
	if ident, ok := arg.(*ast.Ident); ok {
		if _, isRangeVar := rangeLoopVars[ident.Name]; isRangeVar {
			transpilePrintArg(out, arg)
			out.WriteString(" as u32")
			out.WriteString(")")
			return
		}
	}
	transpilePrintArg(out, arg)
	out.WriteString(")")
}

func writeTypeNameFormatArg(out *strings.Builder, arg ast.Expr) {
	// A variable of concrete type has the same %T on every run, so name it
	// here instead of probing the value at run time. Naming a variable has no
	// side effects to preserve, and a nil slice, map or pointer has nothing
	// to probe.
	// Any other operand of a concrete type is named here too, after it is
	// evaluated for its effects: a []T is printed as a slice whatever its
	// defined type, so the value does not tell IDs from []int.
	if typeInfo := GetTypeInfo(); typeInfo != nil {
		if typ := typeInfo.GetType(arg); typ != nil && !types.IsInterface(typ) && !isUntypedBasic(typ) {
			if goName, ok := goStaticTypeName(typ); ok {
				if _, isIdent := unwrapParens(arg).(*ast.Ident); isIdent {
					out.WriteString(strconv.Quote(goName))
					return
				}
				out.WriteString("{ let _ = ")
				TranspileExpression(out, arg)
				out.WriteString("; ")
				out.WriteString(strconv.Quote(goName))
				out.WriteString(" }")
				return
			}
		}
	}
	NeedGoTypeName()
	if writeLocalInterfaceTypeNameFormatArg(out, arg) {
		return
	}
	if writeErrorTypeNameFormatArg(out, arg) {
		return
	}
	var payload strings.Builder
	if writeBareAnyPayloadRef(&payload, arg) {
		out.WriteString(goTypeNameHelperRustName)
		out.WriteString("(")
		out.WriteString(payload.String())
		out.WriteString(")")
		return
	}
	// As in writeFormatAnyPrintArg: the argument reads the variable through
	// its handle, and in a program with goroutines the lock has to end with
	// the argument. "%T: %v" of one variable would wait on itself otherwise.
	// The name is a &'static str, so it outlives the lock.
	if NeedsConcurrentWrapper() {
		out.WriteString("{ let __type_name = ")
		defer out.WriteString("; __type_name }")
	}
	if writeFmtStringerTypeName(out, arg) {
		return
	}
	// An interface{} variable that is not the payload itself (see
	// writeBareAnyPayloadRef) is the interface's cell, even when it is
	// bound bare, as a map range's value is; %v reads it the same way.
	if ident, ok := arg.(*ast.Ident); ok {
		if typeInfo := GetTypeInfo(); typeInfo != nil {
			if typ := typeInfo.GetType(ident); typ != nil {
				if intf, ok := typ.Underlying().(*types.Interface); ok && intf.NumMethods() == 0 {
					// %T of a nil interface value is <nil>.
					out.WriteString("match ")
					out.WriteString(rustIdentForUseWithCapture(ident))
					WriteBorrowMethod(out, false)
					out.WriteString(".as_ref() { Some(__any_value) => ")
					out.WriteString(goTypeNameHelperRustName)
					out.WriteString("(&**__any_value), None => \"<nil>\" }")
					return
				}
			}
		}
	}
	if _, isIdent := arg.(*ast.Ident); !isIdent && isEmptyInterfaceValueExpr(arg) {
		if _, isElement := anySequenceElementIndex(arg); !isElement {
			// Name the type of the value the interface holds, as
			// writeFormatAnyPrintArg prints it: not the type of its text.
			out.WriteString("match (")
			if _, ok := arg.(*ast.SelectorExpr); ok {
				TranspileExpressionContext(out, arg, LValue)
			} else {
				TranspileExpression(out, arg)
			}
			out.WriteString(")")
			WriteBorrowMethod(out, false)
			out.WriteString(".as_ref() { Some(__any_value) => ")
			out.WriteString(goTypeNameHelperRustName)
			out.WriteString("(&**__any_value), None => \"<nil>\" }")
			return
		}
	}
	out.WriteString(goTypeNameHelperRustName)
	out.WriteString("(")
	if ident, ok := arg.(*ast.Ident); ok {
		if isVarBare(ident.Name) {
			out.WriteString(RustIdentForUse(ident))
		} else {
			typeInfo := GetTypeInfo()
			isEmptyInterface := false
			if typeInfo != nil {
				if typ := typeInfo.GetType(ident); typ != nil {
					if intf, ok := typ.Underlying().(*types.Interface); ok && intf.NumMethods() == 0 {
						isEmptyInterface = true
					}
				}
			}
			if isEmptyInterface {
				out.WriteString("&**")
				out.WriteString(RustIdentForUse(ident))
				WriteBorrowMethod(out, false)
				out.WriteString(".as_ref().unwrap()")
			} else {
				out.WriteString(RustIdentForUse(ident))
				WriteBorrowMethod(out, false)
				out.WriteString(".as_ref().unwrap()")
			}
		}
	} else if _, ok := anySequenceElementIndex(arg); ok {
		// The element read is a handle of its own; name what it holds, not
		// the text of the value.
		out.WriteString("&**(")
		TranspileExpression(out, arg)
		out.WriteString(")")
		WriteBorrowMethod(out, false)
		out.WriteString(".as_ref().unwrap()")
	} else {
		out.WriteString("&")
		transpilePrintArg(out, arg)
	}
	out.WriteString(")")
}

func transpileFormatArg(out *strings.Builder, arg ast.Expr, argIndex int, charIndices []int, typeNameIndices []int, unicodeIndices []int, pointerIndices []int, hexFormats map[int]string, stringIndices []int) {
	if !formatArgSetsPlusFlag(arg) {
		transpileFormatArgValue(out, arg, argIndex, charIndices, typeNameIndices, unicodeIndices, pointerIndices, hexFormats, stringIndices)
		return
	}
	if typeInfo := GetTypeInfo(); typeInfo != nil {
		if _, isStruct := types.Unalias(typeInfo.GetType(arg)).Underlying().(*types.Struct); isStruct {
			if printArgVerb != 'v' {
				transpileFormatArgValue(out, arg, argIndex, charIndices, typeNameIndices, unicodeIndices, pointerIndices, hexFormats, stringIndices)
				return
			}
			// A struct read out of its cell is printed inside the scope, as
			// the closure can't hand the value out of the borrow.
			spec := "{}"
			if printArgPlusV {
				spec = "{:#}"
			}
			writeFormatPlusScope(out, printArgPlusV, func(out *strings.Builder) {
				out.WriteString("format!(\"" + spec + "\", ")
				transpileFormatArgValue(out, arg, argIndex, charIndices, typeNameIndices, unicodeIndices, pointerIndices, hexFormats, stringIndices)
				out.WriteString(")")
			})
			return
		}
	}
	// A value an interface holds, or that holds interfaces, prints its
	// structs with their field names under %+v only (#330). Each print sets
	// the flag for its own verb, so a %v inside a String method that a %+v
	// calls still prints without them.
	writeFormatPlusScope(out, printArgPlusV, func(out *strings.Builder) {
		transpileFormatArgValue(out, arg, argIndex, charIndices, typeNameIndices, unicodeIndices, pointerIndices, hexFormats, stringIndices)
	})
}

// formatArgSetsPlusFlag reports whether printing arg sets go_format_plus:
// its verb prints a value, its type, from go/types, can hold an interface
// whose value format_any prints or a struct whose Display reads the flag,
// and the package formats with %+v somewhere, which is when they read it.
func formatArgSetsPlusFlag(arg ast.Expr) bool {
	if !packageFormatsWithPlusV() || printArgVerb == 'T' || printArgVerb == 'p' {
		// %T and %p print no value, so no field names either.
		return false
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		return false
	}
	return typeMayPrintThroughFormatAny(typeInfo.GetType(arg), map[types.Type]bool{})
}

// typeMayPrintThroughFormatAny reports whether a value of typ prints a
// value an interface holds, or a struct: typ is an interface other than
// error, a type parameter, a struct, or a pointer, slice, array or map that
// reaches one. A struct's Display prints its field names when the flag is
// set, as a struct in a slice, a map or an array does under %+v (#382), so
// each print sets the flag for its own verb.
func typeMayPrintThroughFormatAny(typ types.Type, seen map[types.Type]bool) bool {
	if typ == nil || seen[typ] {
		return false
	}
	seen[typ] = true
	if _, ok := types.Unalias(typ).(*types.TypeParam); ok {
		return true
	}
	switch t := types.Unalias(typ).Underlying().(type) {
	case *types.Struct:
		return true
	case *types.Interface:
		return !types.Identical(typ, types.Universe.Lookup("error").Type())
	case *types.Pointer:
		return typeMayPrintThroughFormatAny(t.Elem(), seen)
	case *types.Slice:
		return typeMayPrintThroughFormatAny(t.Elem(), seen)
	case *types.Array:
		return typeMayPrintThroughFormatAny(t.Elem(), seen)
	case *types.Map:
		return typeMayPrintThroughFormatAny(t.Key(), seen) || typeMayPrintThroughFormatAny(t.Elem(), seen)
	default:
		return false
	}
}

// writeFormatPlusScope writes the value write writes inside go_format_plus,
// with the flag set to plus while it prints.
func writeFormatPlusScope(out *strings.Builder, plus bool, write func(out *strings.Builder)) {
	NeedFormatPlusFlag()
	if plus {
		out.WriteString("go_format_plus(true, || ")
	} else {
		out.WriteString("go_format_plus(false, || ")
	}
	write(out)
	out.WriteString(")")
}

func transpileFormatArgValue(out *strings.Builder, arg ast.Expr, argIndex int, charIndices []int, typeNameIndices []int, unicodeIndices []int, pointerIndices []int, hexFormats map[int]string, stringIndices []int) {
	// The nil literal is a nil interface value, which %v and %T print as
	// <nil>.
	if ident, ok := unwrapParens(arg).(*ast.Ident); ok && ident.Name == "nil" {
		if typeInfo := GetTypeInfo(); typeInfo == nil || typeInfo.info == nil || typeInfo.GetObject(ident) == types.Universe.Lookup("nil") {
			if slices.Contains(pointerIndices, argIndex) {
				// %p of the nil interface is a bad verb: %!p(<nil>). The
				// format string holds {:p}, so the value is one whose
				// Pointer impl prints that.
				out.WriteString("{ struct __GoBadPointerVerb; impl std::fmt::Pointer for __GoBadPointerVerb { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { f.write_str(\"%!p(<nil>)\") } } __GoBadPointerVerb }")
				return
			}
			out.WriteString("\"<nil>\".to_string()")
			return
		}
	}
	isTypeNameArg := false
	for _, tnIdx := range typeNameIndices {
		if tnIdx == argIndex {
			isTypeNameArg = true
			break
		}
	}
	isCharArg := false
	for _, charIdx := range charIndices {
		if charIdx == argIndex {
			isCharArg = true
			break
		}
	}
	isUnicodeArg := false
	for _, uIdx := range unicodeIndices {
		if uIdx == argIndex {
			isUnicodeArg = true
			break
		}
	}
	isPointerArg := false
	for _, ptrIdx := range pointerIndices {
		if ptrIdx == argIndex {
			isPointerArg = true
			break
		}
	}

	if isTypeNameArg {
		writeTypeNameFormatArg(out, arg)
	} else if slices.Contains(stringIndices, argIndex) && writeByteSliceFormatTextArg(out, arg) {
		// %s of a []byte prints its text.
	} else if isUnicodeArg {
		transpilePrintArg(out, arg)
		out.WriteString(" as u32")
	} else if isPointerArg {
		transpileFormatPointerArg(out, arg)
	} else if hexSpec, isHexArg := hexFormats[argIndex]; isHexArg {
		transpilePrintHexArg(out, arg, hexSpec)
	} else if isCharArg {
		// Only a range over a string binds a Rust char. Any other rune,
		// such as one from a []rune, is a number: %c prints the character
		// with that code point, and U+FFFD for one that is not valid.
		isAlreadyChar := false
		if ident, ok := arg.(*ast.Ident); ok {
			if varType, isRangeVar := rangeLoopVars[ident.Name]; isRangeVar && varType == "char" {
				isAlreadyChar = true
			}
		}
		if isAlreadyChar {
			transpilePrintArg(out, arg)
		} else {
			out.WriteString("char::from_u32((")
			transpilePrintArg(out, arg)
			out.WriteString(") as i64 as u32).unwrap_or('\\u{FFFD}')")
		}
	} else if NeedsConcurrentWrapper() && transpiledInterfaceMethodCallArgumentNeedsScope(arg) {
		// All the arguments of print! live until the macro is done, and so
		// would the lock on an interface receiver: a second call on the same
		// value, as in Printf("%v %v", s.Area(), s.Perimeter()), waited on
		// the first forever. The block lets go of the lock.
		out.WriteString("{ let __arg_value = ")
		transpilePrintArg(out, arg)
		out.WriteString("; __arg_value }")
	} else if single, isFloat := printArgIsBasicFloat(arg); isFloat && printArgVerb == 'v' {
		// %v of a float is Go's %g with the shortest digits: 1e+06, not
		// Rust's 1000000 (#366).
		NeedGoFloatString()
		out.WriteString("{ let __text = go_float_string((")
		transpilePrintArg(out, arg)
		out.WriteString(") as f64, ")
		if single {
			out.WriteString("true")
		} else {
			out.WriteString("false")
		}
		out.WriteString("); __text }")
	} else {
		transpilePrintArg(out, arg)
	}
}

// writeByteSliceFormatTextArg writes a []byte, or a defined type over one,
// as the string %s prints: its bytes as text, as string(b) does, not the
// [97 98 99] of %v. A String method decides what %s prints, so a type with
// one is left to the usual path.
func writeByteSliceFormatTextArg(out *strings.Builder, arg ast.Expr) bool {
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		return false
	}
	argType := typeInfo.GetType(arg)
	if argType == nil {
		return false
	}
	slice, ok := argType.Underlying().(*types.Slice)
	if !ok {
		return false
	}
	if basic, ok := types.Unalias(slice.Elem()).(*types.Basic); !ok || basic.Kind() != types.Byte {
		return false
	}
	if obj, _, _ := types.LookupFieldOrMethod(argType, true, nil, "String"); obj != nil {
		return false
	}
	out.WriteString(stringFromUTF8Open())
	if isNamedSliceExpression(arg) {
		out.WriteString("{ let __bytes = ")
		writeNamedSliceInnerHandleClone(out, arg)
		out.WriteString("; let __bytes_guard = __bytes")
		WriteBorrowMethod(out, false)
		out.WriteString("; let __bytes_value = __bytes_guard.as_ref().cloned().unwrap_or_default(); __bytes_value }")
	} else {
		writeUnwrappedSliceCloneOrEmpty(out, arg)
	}
	out.WriteString(stringFromUTF8Close())
	return true
}

func transpileFmtPrintf(out *strings.Builder, call *ast.CallExpr) {
	writeFmtMacroCall(out, "print!", call, 0)
}

func writeFmtMacroCall(out *strings.Builder, macro string, call *ast.CallExpr, formatArgIndex int) {
	out.WriteString(macro)
	out.WriteString("(")

	var skipIndices []int
	var charIndices []int
	var stringIndices []int
	var typeNameIndices []int
	var unicodeIndices []int
	var pointerIndices []int
	hexFormats := make(map[int]string)
	var plusVArgs map[int]bool
	var argVerbs map[int]byte
	if len(call.Args) > formatArgIndex {
		if literal, ok := expandedFormat(call, formatArgIndex); ok {
			// Convert Go format verbs to Rust and get skip/char/typeName indices
			format, skips, chars, typeNames, unicodes, pointers, hexes, strs := convertFormatStringWithSkips(literal)
			plusVArgs = formatPlusVArgIndices(literal)
			argVerbs = formatArgVerbs(literal)
			skipIndices = skips
			charIndices = chars
			typeNameIndices = typeNames
			unicodeIndices = unicodes
			pointerIndices = pointers
			hexFormats = hexes
			stringIndices = strs
			if NeedsConcurrentWrapper() {
				// The arguments are written first, so that each can be
				// formatted on its own; see formatArgsEachInOwnFormat.
				var args []string
				for i := formatArgIndex + 1; i < len(call.Args); i++ {
					if slices.Contains(skipIndices, i-formatArgIndex-1) {
						continue
					}
					var arg strings.Builder
					withPrintArgPlusVVerb(plusVArgs[i-formatArgIndex-1], argVerbs[i-formatArgIndex-1], func() {
						transpileFormatArg(&arg, call.Args[i], i-formatArgIndex-1, charIndices, typeNameIndices, unicodeIndices, pointerIndices, hexFormats, stringIndices)
					})
					args = append(args, arg.String())
				}
				if outer, wrapped, ok := formatArgsEachInOwnFormat(format, args); ok {
					out.WriteString(outer)
					for _, arg := range wrapped {
						out.WriteString(", ")
						out.WriteString(arg)
					}
					out.WriteString(")")
					return
				}
			}
			out.WriteString(format)
		} else {
			out.WriteString("\"{}\"")
			out.WriteString(", ")
			writeRuntimeFormatCall(out, call.Args[formatArgIndex], call.Args[formatArgIndex+1:], call.Ellipsis.IsValid(), false)
			out.WriteString(")")
			return
		}

		// Rest of the arguments, skipping those no longer needed
		for i := formatArgIndex + 1; i < len(call.Args); i++ {
			// Check if this argument index should be skipped (0-based in skipIndices)
			shouldSkip := false
			for _, skipIdx := range skipIndices {
				if skipIdx == i-formatArgIndex-1 {
					shouldSkip = true
					break
				}
			}
			if !shouldSkip {
				out.WriteString(", ")
				withPrintArgPlusVVerb(plusVArgs[i-formatArgIndex-1], argVerbs[i-formatArgIndex-1], func() {
					transpileFormatArg(out, call.Args[i], i-formatArgIndex-1, charIndices, typeNameIndices, unicodeIndices, pointerIndices, hexFormats, stringIndices)
				})
			}
		}
	}

	out.WriteString(")")
}

// isOsStderr checks if an expression is os.Stderr
func isOsStderr(expr ast.Expr) bool {
	sel, ok := expr.(*ast.SelectorExpr)
	if !ok {
		return false
	}
	ident, ok := sel.X.(*ast.Ident)
	return ok && ident.Name == "os" && sel.Sel.Name == "Stderr"
}

func transpileFmtFprintln(out *strings.Builder, call *ast.CallExpr) {
	if len(call.Args) < 1 {
		out.WriteString("/* ERROR: fmt.Fprintln requires at least 1 argument */")
		return
	}
	if fmtFprintfTargetIsStringsBuilder(call.Args[0]) {
		writeStringsBuilderFormattedWrite(out, call.Args[0], func() {
			writeFmtFprintlnFormatCall(out, call)
		})
		return
	}
	// A file, a bytes.Buffer or a type with its own Write gets the line,
	// as Fprint and Fprintf already do. Only os.Stdout, os.Stderr and
	// writers the translator cannot reach print to the terminal.
	if fmtFprintfTargetIsByteWriter(call.Args[0]) {
		writeFprintByteWriterTuple(out, call, func() { writeFmtFprintlnFormatCall(out, call) })
		return
	}
	if fmtFprintfTargetHasUserWriteMethod(call.Args[0]) {
		writeFprintUserWriteTuple(out, call, func() { writeFmtFprintlnFormatCall(out, call) })
		return
	}
	if fmtFprintSpreadsAnySlice(call) {
		// Fprintln(w, args...) prints each element of args.
		if isOsStderr(call.Args[0]) {
			out.WriteString("eprint!(\"{}\", ")
		} else {
			out.WriteString("print!(\"{}\", ")
		}
		writeFmtFprintlnFormatCall(out, call)
		out.WriteString(")")
		return
	}
	// Check if writing to stderr
	if isOsStderr(call.Args[0]) {
		out.WriteString("eprintln!")
		out.WriteString("(")
		// Remaining args (skip the writer)
		remaining := call.Args[1:]
		if len(remaining) > 0 {
			out.WriteString("\"")
			for i := range remaining {
				if i > 0 {
					out.WriteString(" ")
				}
				out.WriteString("{}")
			}
			out.WriteString("\"")
			for _, arg := range remaining {
				out.WriteString(", ")
				transpilePrintArgString(out, arg)
			}
		}
		out.WriteString(")")
	} else {
		// Default to stdout for os.Stdout or other writers
		out.WriteString("println!")
		out.WriteString("(")
		remaining := call.Args[1:]
		if len(remaining) > 0 {
			out.WriteString("\"")
			for i := range remaining {
				if i > 0 {
					out.WriteString(" ")
				}
				out.WriteString("{}")
			}
			out.WriteString("\"")
			for _, arg := range remaining {
				out.WriteString(", ")
				transpilePrintArgString(out, arg)
			}
		}
		out.WriteString(")")
	}
}

// fmtFprintSpreadsAnySlice reports whether call is Fprint(w, args...) or
// Fprintln(w, args...) with args a []any, whose elements are the operands.
func fmtFprintSpreadsAnySlice(call *ast.CallExpr) bool {
	return call.Ellipsis.IsValid() && len(call.Args) == 2 && isEmptyInterfaceSliceArgument(call.Args[1])
}

func writeFmtFprintlnFormatCall(out *strings.Builder, call *ast.CallExpr) {
	if fmtFprintSpreadsAnySlice(call) {
		NeedFormatAnySlice()
		TrackImport("Any")
		out.WriteString("format!(\"{}\\n\", format_any_variadic(&")
		writeSprintVariadicSlice(out, call.Args[1])
		out.WriteString("))")
		return
	}
	out.WriteString("format!(")
	remaining := call.Args[1:]
	if len(remaining) == 0 {
		out.WriteString("\"\\n\"")
	} else {
		out.WriteString("\"")
		for i := range remaining {
			if i > 0 {
				out.WriteString(" ")
			}
			out.WriteString("{}")
		}
		out.WriteString("\\n\"")
		for _, arg := range remaining {
			out.WriteString(", ")
			transpilePrintArgString(out, arg)
		}
	}
	out.WriteString(")")
}

func transpileFmtFprintf(out *strings.Builder, call *ast.CallExpr) {
	if len(call.Args) < 2 {
		out.WriteString("/* ERROR: fmt.Fprintf requires at least 2 arguments */")
		return
	}
	if fmtFprintfTargetIsStringsBuilder(call.Args[0]) {
		writeStringsBuilderFormattedWrite(out, call.Args[0], func() {
			writeFmtMacroCall(out, "format!", call, 1)
		})
		return
	}
	if fmtFprintfTargetIsByteWriter(call.Args[0]) {
		writeFprintfByteWriterTuple(out, call)
		return
	}
	if fmtFprintfTargetHasUserWriteMethod(call.Args[0]) {
		writeFprintfUserWriteTuple(out, call)
		return
	}
	// Check if writing to stderr
	macro := "print!"
	if isOsStderr(call.Args[0]) {
		macro = "eprint!"
	}
	writeFmtMacroCall(out, macro, call, 1)
}

// fmt.Fprint writes its operands as fmt.Print prints them, to the writers
// fmt.Fprintf writes to.
func transpileFmtFprint(out *strings.Builder, call *ast.CallExpr) {
	if len(call.Args) < 1 {
		out.WriteString("/* ERROR: fmt.Fprint requires at least 1 argument */")
		return
	}
	writeOperands := func(macro string) func() {
		return func() {
			out.WriteString(macro)
			out.WriteString("(")
			if fmtFprintSpreadsAnySlice(call) {
				// Fprint(w, args...) prints each element of args.
				out.WriteString("\"{}\", ")
				writeSprintVariadicAny(out, call.Args[1])
			} else if len(call.Args) > 1 {
				writePrintOperandsFormat(out, call.Args[1:], false)
			} else {
				out.WriteString("\"\"")
			}
			out.WriteString(")")
		}
	}
	switch {
	case fmtFprintfTargetIsStringsBuilder(call.Args[0]):
		writeStringsBuilderFormattedWrite(out, call.Args[0], writeOperands("format!"))
	case fmtFprintfTargetIsByteWriter(call.Args[0]):
		writeFprintByteWriterTuple(out, call, writeOperands("format!"))
	case fmtFprintfTargetHasUserWriteMethod(call.Args[0]):
		writeFprintUserWriteTuple(out, call, writeOperands("format!"))
	case isOsStderr(call.Args[0]):
		writeOperands("eprint!")()
	default:
		writeOperands("print!")()
	}
}

func writeStringsBuilderFormattedWrite(out *strings.Builder, target ast.Expr, writeFormatted func()) {
	if isStringsBuilderReceiverBare(target) {
		writeStringsBuilderRawReceiver(out, target)
	} else {
		out.WriteString("(*")
		writeStringsBuilderReceiverHandle(out, target)
		WriteBorrowMethod(out, true)
		out.WriteString(".as_mut().unwrap())")
	}
	if fmtFprintfTargetIsSourceMappedStringsBuilder(target) {
		out.WriteString(".write_string(")
		WriteWrapperPrefix(out)
		writeFormatted()
		WriteWrapperSuffix(out)
		out.WriteString(")")
		return
	}
	out.WriteString(".push_str(&")
	writeFormatted()
	out.WriteString(")")
}

func fmtFprintfTargetIsStringsBuilder(expr ast.Expr) bool {
	typeInfo := GetTypeInfo()
	return typeInfo != nil && isStringsBuilderReceiverType(typeInfo.GetType(expr))
}

func fmtFprintfTargetIsSourceMappedStringsBuilder(expr ast.Expr) bool {
	typeInfo := GetTypeInfo()
	return typeInfo != nil && isSourceMappedStringsBuilderReceiverType(typeInfo.GetType(expr))
}

func fmtFprintfTargetIsByteWriter(expr ast.Expr) bool {
	typeInfo := GetTypeInfo()
	return typeInfo != nil && isByteWriterReceiverType(typeInfo.GetType(expr)) &&
		!isSourceMappedBytesBufferReceiverType(typeInfo.GetType(expr)) &&
		!isSourceMappedIoWriterReceiverType(typeInfo.GetType(expr))
}

// fmtFprintfTargetHasUserWriteMethod reports whether the Fprintf target is a
// type that satisfies io.Writer via its own Write([]byte) (int, error) method.
// The stdlib path (bytes.Buffer, io.Writer) is handled by
// fmtFprintfTargetIsByteWriter and takes priority. os.Stdout/os.Stderr are
// excluded so they continue to route through print!/eprint! at the call site.
func fmtFprintfTargetHasUserWriteMethod(expr ast.Expr) bool {
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		return false
	}
	typ := typeInfo.GetType(expr)
	if typ == nil || (isByteWriterReceiverType(typ) &&
		!isSourceMappedBytesBufferReceiverType(typ) &&
		!isSourceMappedIoWriterReceiverType(typ)) {
		return false
	}
	if isOsStdoutOrStderr(expr) {
		return false
	}
	return hasByteSliceWriteMethod(typ)
}

// isOsStdoutOrStderr reports whether expr is the selector `os.Stdout` or
// `os.Stderr`. Both are *os.File and would otherwise match the user-defined
// writer path; the existing print!/eprint! lowering must take priority.
func isOsStdoutOrStderr(expr ast.Expr) bool {
	sel, ok := expr.(*ast.SelectorExpr)
	if !ok {
		return false
	}
	ident, ok := sel.X.(*ast.Ident)
	if !ok || ident.Name != "os" {
		return false
	}
	return sel.Sel.Name == "Stdout" || sel.Sel.Name == "Stderr"
}

// writeFprintfByteWriterTuple emits a block expression that formats the args,
// writes them to the target's __go_write_bytes, and returns the Go
// (int, error) shape so `n, err := fmt.Fprintf(...)` destructures correctly.
func writeFprintfByteWriterTuple(out *strings.Builder, call *ast.CallExpr) {
	writeFprintByteWriterTuple(out, call, func() { writeFmtMacroCall(out, "format!", call, 1) })
}

func writeFprintByteWriterTuple(out *strings.Builder, call *ast.CallExpr, writeFormatted func()) {
	TrackImport("Error")
	errorInner := externalStubErrorInnerType()
	out.WriteString("{ let __s = ")
	writeFormatted()
	out.WriteString("; let __n = __s.len() as " + rustIntType() + "; (*")
	TranspileExpressionContext(out, call.Args[0], LValue)
	WriteBorrowMethod(out, false)
	out.WriteString(".as_ref().unwrap()).__go_write_bytes(__s.as_bytes()); (__n, ")
	out.WriteString(wrappedExternalStubNoneExpr(errorInner))
	out.WriteString(") }")
}

// writeFprintfUserWriteTuple emits a block expression that formats the args
// and calls the target's user-defined `write` method with the formatted bytes.
// The user's write returns the Go (int, error) shape directly, so the block
// evaluates to a value that destructures as `n, err := fmt.Fprintf(...)`.
// The user's Write has a pointer receiver and mutates state, so it is emitted
// in Rust with &mut self — the wrapped path must use borrow_mut/as_mut.
func writeFprintfUserWriteTuple(out *strings.Builder, call *ast.CallExpr) {
	writeFprintUserWriteTuple(out, call, func() { writeFmtMacroCall(out, "format!", call, 1) })
}

func writeFprintUserWriteTuple(out *strings.Builder, call *ast.CallExpr, writeFormatted func()) {
	TrackImport("Error")
	out.WriteString("{ let __s = ")
	writeFormatted()
	out.WriteString("; ")
	if fmtFprintfTargetIsBareReceiver(call.Args[0]) || isExpressionResultBare(call.Args[0]) {
		out.WriteString("(*")
		TranspileExpressionContext(out, call.Args[0], LValue)
		out.WriteString(")")
	} else if pointee, ok := fprintWriterPointeeRustType(call.Args[0]); ok {
		// The write holds no lock on the writer's cell while it runs, as a
		// method call holds none (#542): a Write that waits, on a sync.Mutex
		// or a pipe's reader, would otherwise wait holding it.
		out.WriteString("let __recv = ")
		TranspileExpressionContext(out, call.Args[0], LValue)
		out.WriteString(".clone(); let __recv_ptr: *mut " + pointee + " = { let mut __recv_guard = __recv")
		WriteBorrowMethod(out, true)
		out.WriteString("; __recv_guard.as_mut().unwrap() as *mut " + pointee + " }; unsafe { &mut *__recv_ptr }")
	} else {
		out.WriteString("(*")
		TranspileExpressionContext(out, call.Args[0], LValue)
		WriteBorrowMethod(out, true)
		out.WriteString(".as_mut().unwrap())")
	}
	out.WriteString(".write(")
	out.WriteString(wrappedExternalStubExpr("Vec<u8>", "__s.into_bytes()"))
	out.WriteString(") }")
}

// fprintWriterPointeeRustType returns the Rust type of the writer that
// fmt.Fprint's target, a pointer to it, points to.
func fprintWriterPointeeRustType(expr ast.Expr) (string, bool) {
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		return "", false
	}
	ptr, ok := types.Unalias(typeInfo.GetType(expr)).(*types.Pointer)
	if !ok {
		return "", false
	}
	named, ok := types.Unalias(ptr.Elem()).(*types.Named)
	if !ok || typeMentionsTypeParam(named) {
		return "", false
	}
	rustType := goTypesTypeToRust(named)
	return rustType, rustType != ""
}

// fmtFprintfTargetIsBareReceiver reports whether expr is the current method's
// receiver identifier. The Rust receiver renames to `self` which is a bare
// reference, not a wrapped handle, so `.borrow().as_ref().unwrap()` must be
// skipped.
func fmtFprintfTargetIsBareReceiver(expr ast.Expr) bool {
	ident, ok := expr.(*ast.Ident)
	if !ok {
		return false
	}
	return isCurrentReceiverIdent(ident)
}

// printArgSliceFieldChecked is set while the print argument of a slice field
// is written where its cell is known to hold a slice.
var printArgSliceFieldChecked bool

// writeNilSliceFieldPrintArg writes a struct's slice field, t.Tags, as a
// print argument. A nil slice field is a cell that holds nothing, which
// prints as []: the slice printers read the slice out of the field, which
// would panic, so they print only a field that holds one. The field is
// read twice, so its operand must read the same both times.
func writeNilSliceFieldPrintArg(out *strings.Builder, arg ast.Expr) bool {
	if printArgSliceFieldChecked {
		return false
	}
	sel, ok := unwrapParens(arg).(*ast.SelectorExpr)
	if !ok || selectorRValueReturnsWrappedHandle(sel) || !printOperandIsRepeatable(sel.X) {
		return false
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.info == nil {
		return false
	}
	selection := typeInfo.info.Selections[sel]
	if selection == nil || selection.Kind() != types.FieldVal || len(selection.Index()) != 1 {
		// A field promoted from an embedded struct is reached through
		// mutable borrows, which an operand printed before it may hold.
		return false
	}
	if _, isSlice := types.Unalias(selection.Type()).(*types.Slice); !isSlice {
		return false
	}
	out.WriteString("{ let __slice_field = ")
	TranspileExpressionContext(out, sel, LValue)
	out.WriteString(".clone(); if __slice_field")
	WriteBorrowMethod(out, false)
	out.WriteString(".is_none() { \"[]\".to_string() } else { format!(\"{}\", ")
	printArgSliceFieldChecked = true
	defer func() { printArgSliceFieldChecked = false }()
	transpilePrintArg(out, arg)
	out.WriteString(") } }")
	return true
}

// printOperandIsRepeatable reports whether reading expr twice reads the same
// value and does nothing else: a variable, a field or element of one, or what
// a pointer variable points at.
func printOperandIsRepeatable(expr ast.Expr) bool {
	switch e := expr.(type) {
	case *ast.Ident:
		return e.Name != "_"
	case *ast.ParenExpr:
		return printOperandIsRepeatable(e.X)
	case *ast.SelectorExpr:
		return printOperandIsRepeatable(e.X)
	case *ast.StarExpr:
		return printOperandIsRepeatable(e.X)
	case *ast.IndexExpr:
		typeInfo := GetTypeInfo()
		if typeInfo == nil {
			return false
		}
		typ := typeInfo.GetType(e.X)
		if typ == nil {
			return false
		}
		if _, isMap := typ.Underlying().(*types.Map); isMap {
			return false
		}
		return printOperandIsRepeatable(e.X) && shiftIndexIsPure(e.Index)
	default:
		return false
	}
}

func formatSliceArgumentIsBareValue(arg ast.Expr) bool {
	if isExpressionResultBare(arg) {
		return true
	}
	if star, ok := unwrapParens(arg).(*ast.StarExpr); ok {
		// *p for p := &arr reads a copy of the array out of its handle,
		// and *p for p := &xs a copy of the slice's header.
		if typeInfo := GetTypeInfo(); typeInfo != nil && (typeInfo.IsPointerToArray(star.X) || pointsToUnnamedSlice(typeInfo.GetType(star.X))) {
			return true
		}
	}
	if sel, ok := arg.(*ast.SelectorExpr); ok {
		if ident, ok := unwrapParens(sel.X).(*ast.Ident); ok && (isSliceElemPtrVar(ident.Name) || isArrayElemPtrVar(ident.Name)) {
			// p.Tags for p := &tasks[i] reads the field's handle.
			return false
		}
		return !selectorRValueReturnsWrappedHandle(arg)
	}
	return false
}

// writeNamedSlicePrintArg prints a value of a named slice type, "type Ints
// []int", as Go prints the slice: the elements are in the handle inside the
// newtype, which has no Display of its own.
// writeNamedArrayPrintArg prints a value of "type d [3]rune", a newtype over
// the array's cell, through the Display its declaration gives it.
// mapArrayValueFormatter returns the helper that prints a value of a
// map[K][N]T or map[K][N][M]T of numbers, strings or bools: a Rust array,
// which format_map cannot print as it has no Display.
func mapArrayValueFormatter(mapType types.Type) (string, bool) {
	if mapType == nil {
		return "", false
	}
	m, ok := types.Unalias(mapType).Underlying().(*types.Map)
	if !ok {
		return "", false
	}
	isPrintedBasic := func(typ types.Type) bool {
		basic, ok := types.Unalias(typ).(*types.Basic)
		return ok && basic.Info()&(types.IsBoolean|types.IsInteger|types.IsFloat|types.IsString) != 0
	}
	array, ok := types.Unalias(m.Elem()).(*types.Array)
	if !ok {
		return "", false
	}
	if isPrintedBasic(array.Elem()) {
		return "format_slice_values", true
	}
	if row, ok := types.Unalias(array.Elem()).(*types.Array); ok && isPrintedBasic(row.Elem()) {
		return "format_nested_slice_values", true
	}
	return "", false
}

// mapValuesAreSlices reports whether mapType is a map whose values are
// slices.
func mapValuesAreSlices(mapType types.Type) bool {
	if mapType == nil {
		return false
	}
	m, ok := types.Unalias(mapType).Underlying().(*types.Map)
	if !ok {
		return false
	}
	_, isSlice := types.Unalias(m.Elem()).Underlying().(*types.Slice)
	return isSlice
}

// mapValuesAreEmptyInterfaces reports whether mapType is a map of
// interface{} values, map[string]any say.
func mapValuesAreEmptyInterfaces(mapType types.Type) bool {
	if mapType == nil {
		return false
	}
	m, ok := types.Unalias(mapType).Underlying().(*types.Map)
	return ok && isEmptyInterfaceType(m.Elem())
}

// mapKeysAreBasicArrays reports whether mapType is a map whose keys are
// arrays of numbers, strings, bools or structs, or arrays of such arrays at
// any depth, which have no Display for format_map to print. Their innermost
// elements have one, which prints each element as fmt does (#363).
func mapKeysAreBasicArrays(mapType types.Type) bool {
	if mapType == nil {
		return false
	}
	m, ok := types.Unalias(mapType).Underlying().(*types.Map)
	if !ok {
		return false
	}
	array, ok := types.Unalias(m.Key()).(*types.Array)
	if !ok {
		return false
	}
	elem := array.Elem()
	for {
		inner, ok := types.Unalias(elem).(*types.Array)
		if !ok {
			break
		}
		elem = inner.Elem()
	}
	if _, ok := types.Unalias(elem).Underlying().(*types.Struct); ok {
		return true
	}
	basic, ok := types.Unalias(elem).(*types.Basic)
	return ok && basic.Info()&(types.IsBoolean|types.IsInteger|types.IsFloat|types.IsString) != 0
}

// mapArrayKeyText is the expression that prints the array key keyVar of the
// map type mapType, which mapKeysAreBasicArrays accepts, as fmt prints it:
// each array level prints in brackets, [[{1} {2}] [{3} {4}]] for a
// [2][2]K key, and each innermost element prints through its Display.
func mapArrayKeyText(mapType types.Type, keyVar string) string {
	m, ok := types.Unalias(mapType).Underlying().(*types.Map)
	if !ok {
		return "format_slice_values(&" + keyVar + "[..])"
	}
	return arrayKeyText(m.Key(), keyVar, 0)
}

// mapArrayKeyFormat is mapArrayKeyText for a map whose keys
// mapKeysAreBasicArrays accepts, and empty for any other map.
func mapArrayKeyFormat(mapType types.Type, keyVar string) string {
	if !mapKeysAreBasicArrays(mapType) {
		return ""
	}
	return mapArrayKeyText(mapType, keyVar)
}

func arrayKeyText(keyType types.Type, keyVar string, depth int) string {
	array, ok := types.Unalias(keyType).(*types.Array)
	if !ok {
		return "format_slice_values(&" + keyVar + "[..])"
	}
	if _, nested := types.Unalias(array.Elem()).(*types.Array); !nested {
		return "format_slice_values(&" + keyVar + "[..])"
	}
	elemVar := "__key_row_" + strconv.Itoa(depth)
	return "format!(\"[{}]\", " + keyVar + ".iter().map(|" + elemVar + "| " + arrayKeyText(array.Elem(), elemVar, depth+1) + ").collect::<Vec<_>>().join(\" \"))"
}

// writeMapWithArrayKeysDisplay prints a map whose keys are arrays: each key
// prints as its elements, in key order, which is the order fmt sorts array
// keys in.
func writeMapWithArrayKeysDisplay(out *strings.Builder, mapType types.Type, writeHandle func()) {
	writeMapWithArrayKeysDisplayOf(out, mapType, writeHandle, false)
}

// writeMapWithArrayKeysDisplayOf is writeMapWithArrayKeysDisplay for a map
// whose values are interface{} values when anyValues: each value prints as
// fmt prints the value it holds.
func writeMapWithArrayKeysDisplayOf(out *strings.Builder, mapType types.Type, writeHandle func(), anyValues bool) {
	NeedFormatMap()
	NeedFormatSlice()
	TrackImport("Display")
	if anyValues {
		NeedFormatAnyNested()
		// Each value is copied out of its entry before it prints.
		NeedAnyClone()
	} else {
		NeedGoDisplayValue()
	}
	// The entries are copied out and the map's lock released first, so a
	// value's String method that reads the map does not wait on it.
	out.WriteString("{ let __map_holder = ")
	writeHandle()
	out.WriteString(".clone(); let __map_entries = { let __map_guard = __map_holder")
	WriteBorrowMethod(out, false)
	out.WriteString("; __map_guard.as_ref().map(|__map| __map.iter().map(|(__key, __value)| (__key.clone(), __value.clone())).collect::<Vec<_>>()) }; match __map_entries { Some(__map_entries) => format!(\"map[{}]\", __map_entries.iter().map(|(__key, __value)| { ")
	if anyValues {
		// The value is copied out too, so its String method may read its
		// own entry; one with no copy prints in place.
		out.WriteString("let __value_copy = { let __value_guard = __value")
		WriteBorrowMethod(out, false)
		out.WriteString("; __value_guard.as_ref().map(|__value| go_any_try_clone(__value.as_ref())) }; let __value_text = match __value_copy { Some(Some(__value)) => format_any_nested(__value.as_ref()), Some(None) => { let __value_guard = __value")
		WriteBorrowMethod(out, false)
		out.WriteString("; __value_guard.as_ref().map(|__value| format_any_nested(__value.as_ref())).unwrap_or_else(|| \"<nil>\".to_string()) } None => \"<nil>\".to_string() }; ")
	} else {
		// A pointer whose element type's String has a pointer receiver
		// prints through String, which the element's Display doesn't call
		// (#467).
		valueText := "go_display_value(__value)"
		if m, ok := types.Unalias(mapType).Underlying().(*types.Map); ok {
			if ptr, ok := types.Unalias(m.Elem()).(*types.Pointer); ok && !isConcreteGoErrorValue(ptr) {
				if textFn, ok := pointerOnlyStringTextFn(ptr); ok {
					valueText = textFn + "(__value)"
				}
			}
		}
		out.WriteString("let __value_copy = { let __value_guard = __value")
		WriteBorrowMethod(out, false)
		out.WriteString("; __value_guard.as_ref().cloned() }; let __value_text = __value_copy.as_ref().map(|__value| " + valueText + ").unwrap_or_else(|| \"<nil>\".to_string()); ")
	}
	out.WriteString("format!(\"{}:{}\", " + mapArrayKeyText(mapType, "__key") + ", __value_text) }).collect::<Vec<_>>().join(\" \")), None => \"map[]\".to_string() } }")
}

// mapValuesAreBasicMaps reports whether mapType is a map whose values are
// maps of numbers, strings or bools, map[string]map[string]int.
func mapValuesAreBasicMaps(mapType types.Type) bool {
	if mapType == nil {
		return false
	}
	m, ok := types.Unalias(mapType).Underlying().(*types.Map)
	if !ok {
		return false
	}
	if named, ok := types.Unalias(m.Elem()).(*types.Named); ok && typeHasGoStringMethod(named) {
		return false
	}
	// A defined map value is a newtype that prints through its own Display.
	inner, ok := types.Unalias(m.Elem()).(*types.Map)
	if !ok {
		return false
	}
	basic, ok := types.Unalias(inner.Elem()).(*types.Basic)
	return ok && basic.Info()&(types.IsBoolean|types.IsInteger|types.IsFloat|types.IsString) != 0
}

// writeMapEntriesCopyMatch writes, after the map's handle, the copy of its
// entries in key order and the opening of a match on it whose Some arm
// names the copy __map: a printer iterates the copy after the map's lock is
// released, so a key's or value's String method that reads the map does not
// wait on the lock printing would hold.
func writeMapEntriesCopyMatch(out *strings.Builder) {
	out.WriteString(".clone(); let __map_entries = { let __map_guard = __map_holder")
	WriteBorrowMethod(out, false)
	out.WriteString("; __map_guard.as_ref().map(|__map| __map.iter().map(|(__k, __v)| (__k.clone(), __v.clone())).collect::<Vec<_>>()) }; match __map_entries { Some(__map) => ")
}

// writeMapOfMapsDisplay prints a map whose values are maps as fmt does,
// map[a:map[b:2]], in key order. Each value is the cell of an inner map,
// which format_map takes; the inner map has no Display of its own. An inner
// map of slices prints a nil slice as [].
func writeMapOfMapsDisplay(out *strings.Builder, writeHandle func(), innerSlices bool) {
	NeedGoDisplayValue()
	NeedFormatMap()
	TrackImport("Display")
	TrackImport("Ord")
	innerFormat := "format_map(__v)"
	if innerSlices {
		innerFormat = "format_map_nil(__v, \"[]\")"
	}
	out.WriteString("{ let __map_holder = ")
	writeHandle()
	writeMapEntriesCopyMatch(out)
	out.WriteString("format!(\"map[{}]\", __map.iter().map(|(__k, __v)| format!(\"{}:{}\", go_display_value(__k), " + innerFormat + ")).collect::<Vec<_>>().join(\" \")), None => \"map[]\".to_string() } }")
}

// mapValuesAreMapsOfSlicesOrStructs reports whether mapType is a map whose
// values are maps of slices of numbers, strings or bools, or maps of
// structs, map[string]map[string][]int or map[string]map[string]Point, and
// whether the inner values are slices.
func mapValuesAreMapsOfSlicesOrStructs(mapType types.Type) (bool, bool) {
	if mapType == nil {
		return false, false
	}
	m, ok := types.Unalias(mapType).Underlying().(*types.Map)
	if !ok || typeHasGoStringMethod(m.Elem()) {
		return false, false
	}
	// The inner maps must be bare maps; a defined map value is a newtype
	// whose handle is inside it.
	inner, ok := types.Unalias(m.Elem()).(*types.Map)
	if !ok || typeHasGoStringMethod(inner.Elem()) {
		return false, false
	}
	switch elem := types.Unalias(inner.Elem()).(type) {
	case *types.Slice:
		basic, ok := types.Unalias(elem.Elem()).(*types.Basic)
		return true, ok && basic.Info()&(types.IsBoolean|types.IsInteger|types.IsFloat|types.IsString) != 0
	case *types.Named:
		// A struct of the program prints through its Display.
		_, isStruct := elem.Underlying().(*types.Struct)
		return false, isStruct && typeNeedsGoValueClone(elem)
	}
	return false, false
}

// writeMapOfArraysDisplay prints a map whose values are arrays as fmt does,
// map[k:[1 2] ...] in key order, through formatter for each value.
// writeHandle writes the map's handle.
func writeMapOfArraysDisplay(out *strings.Builder, formatter string, writeHandle func()) {
	writeMapOfArraysDisplayWithKeys(out, formatter, writeHandle, "")
}

// writeMapOfArraysDisplayWithKeys is writeMapOfArraysDisplay for a map whose
// keys are arrays too when arrayKeyText, the expression that prints the key
// __k, is not empty: each key prints as its elements.
func writeMapOfArraysDisplayWithKeys(out *strings.Builder, formatter string, writeHandle func(), arrayKeyText string) {
	NeedFormatSlice()
	if formatter == "format_nested_slice_values" {
		NeedFormatNestedSlice()
	}
	TrackImport("Display")
	keyFormat := "go_display_value(__k)"
	if arrayKeyText != "" {
		keyFormat = arrayKeyText
	} else {
		NeedGoDisplayValue()
	}
	out.WriteString("{ let __map_holder = ")
	writeHandle()
	writeMapEntriesCopyMatch(out)
	out.WriteString("format!(\"map[{}]\", __map.iter().map(|(__k, __v)| format!(\"{}:{}\", " + keyFormat + ", ")
	out.WriteString(formatter)
	out.WriteString("(&__v")
	WriteBorrowMethod(out, false)
	out.WriteString(".as_ref().unwrap()[..]))).collect::<Vec<_>>().join(\" \")), None => \"map[]\".to_string() } }")
}

func writeNamedArrayPrintArg(out *strings.Builder, arg ast.Expr, argType types.Type) bool {
	named, ok := types.Unalias(argType).(*types.Named)
	if !ok || typeHasGoStringMethod(argType) {
		return false
	}
	array, ok := named.Underlying().(*types.Array)
	if !ok {
		return false
	}
	typeInfo := GetTypeInfo()
	// A package translated from source gives its defined arrays the same
	// Display (#587).
	if typeInfo == nil || named.Obj() == nil || (named.Obj().Pkg() != typeInfo.pkg && !namedTypeIsSourceMapped(named)) {
		return false
	}
	// The newtype's Display prints the cells: "[3]int", or the rows of
	// "[2][2]int", or cells with a Display of their own, as the Pairs of
	// "type Grid [2]Pair" and the Points of "type Pair [2]Point" (#402),
	// or the addresses of "[2]*int".
	// A call's result is the array's cell, which holds the newtype.
	writeValue := func() {
		if call, ok := unwrapParens(arg).(*ast.CallExpr); ok && expressionReturnsWrappedValueForExtraction(typeInfo, call) {
			out.WriteString("(*")
			TranspileExpression(out, arg)
			WriteBorrowMethod(out, false)
			out.WriteString(".as_ref().unwrap())")
			return
		}
		TranspileExpression(out, arg)
	}
	if _, pointers := definedArrayPointerCells(named); pointers {
		writeValue()
		return true
	}
	if isEmptyInterfaceType(array.Elem()) {
		// Its Display prints each element as the value it holds (#616).
		writeValue()
		return true
	}
	if row, isRow := types.Unalias(array.Elem()).(*types.Array); isRow {
		if _, deeper := types.Unalias(row.Elem()).(*types.Array); deeper || !arrayCellIsPrintedBasic(row.Elem()) {
			return false
		}
	} else if !arrayCellIsPrintedBasic(array.Elem()) {
		// Cells with a Display of their own: defined arrays, and structs
		// and Stringers as %v prints them, not %+v's field names.
		if printArgPlusV {
			return false
		}
		if formatter, ok := definedArrayDisplayFormatter(named); !ok || (formatter != "format_slice" && formatter != "format_nested_slice") {
			return false
		}
	}
	writeValue()
	return true
}

// writeNamedCollectionStringerPrintArg prints a value of a named slice,
// array or map type that has a String method through it: the newtype's
// Display calls String (DEV-234).
func writeNamedCollectionStringerPrintArg(out *strings.Builder, arg ast.Expr, argType types.Type) bool {
	if argType == nil || !typeHasGoStringMethod(argType) || !printArgUsesStringMethod() {
		return false
	}
	if _, isNamed := types.Unalias(argType).(*types.Named); !isNamed {
		return false
	}
	TrackImport("Display")
	out.WriteString("format!(\"{}\", ")
	if mapIndexReadsNamedArrayValue(arg) {
		// m[k] of a defined array is Go's copy of the entry's array,
		// the newtype itself, not a cell.
		TranspileExpression(out, arg)
	} else {
		writeUnwrappedForFormat(out, arg)
	}
	out.WriteString(")")
	return true
}

// mapIndexReadsNamedArrayValue reports whether arg is m[k] for a map whose
// values are of a defined array type, as map[string]IPAddr for type IPAddr
// [4]byte: the read is a copy of the array's newtype.
func mapIndexReadsNamedArrayValue(arg ast.Expr) bool {
	index, ok := unwrapParens(arg).(*ast.IndexExpr)
	typeInfo := GetTypeInfo()
	if !ok || typeInfo == nil || !typeInfo.IsMap(index.X) {
		return false
	}
	named, ok := types.Unalias(typeInfo.GetType(arg)).(*types.Named)
	if !ok {
		return false
	}
	_, isArray := named.Underlying().(*types.Array)
	return isArray
}

func writeNamedSlicePrintArg(out *strings.Builder, arg ast.Expr, argType types.Type) bool {
	_, sliceType, ok := namedSliceTypeForExpr(arg)
	if !ok || typeHasGoStringMethod(argType) {
		return false
	}
	isPrintedBasic := func(typ types.Type) bool {
		basic, ok := types.Unalias(typ).(*types.Basic)
		return ok && basic.Info()&(types.IsBoolean|types.IsInteger|types.IsFloat|types.IsString) != 0
	}
	var handle strings.Builder
	switch elem := types.Unalias(sliceType.Elem()).(type) {
	case *types.Slice:
		if !isPrintedBasic(elem.Elem()) {
			return false
		}
		writeNamedSliceInnerHandleClone(&handle, arg)
		NeedFormatNestedSlice()
		out.WriteString("format_nested_slice(&")
	default:
		if !isPrintedBasic(elem) {
			return writeNamedSliceDisplayPrintArg(out, arg, argType)
		}
		writeNamedSliceInnerHandleClone(&handle, arg)
		NeedFormatSlice()
		TrackImport("Display")
		out.WriteString("format_slice(&")
	}
	out.WriteString(handle.String())
	out.WriteString(")")
	return true
}

// writeNamedSliceDisplayPrintArg prints a value of a defined slice type of
// structs, pointers or interfaces, "type People []Person", through the
// newtype's Display, which prints its elements as fmt prints them in a
// slice: through String for a *T that has it, and with the field names
// under %+v (#583). The slice helpers take a slice's cell, which the
// newtype holds rather than is.
func writeNamedSliceDisplayPrintArg(out *strings.Builder, arg ast.Expr, argType types.Type) bool {
	named, sliceType, ok := namedSliceTypeFromType(argType)
	typeInfo := GetTypeInfo()
	if !ok || typeInfo == nil || (named.Obj().Pkg() != typeInfo.pkg && !namedTypeIsSourceMapped(named)) {
		return false
	}
	if _, displayed := sequenceDisplayFormatter(sliceType.Elem()); !displayed {
		return false
	}
	// The newtype is made again around the slice's handle, which reads
	// it the same way from a variable, a field, an element or a call.
	TrackImport("Display")
	out.WriteString("format!(\"{}\", " + goTypesNamedTypeToRust(named) + "(")
	writeNamedSliceInnerHandleClone(out, arg)
	out.WriteString("))")
	return true
}

func writeNestedBasicSlicePrintArg(out *strings.Builder, arg ast.Expr, argType types.Type) bool {
	// A slice or array of slices or arrays: [][]int, or [3][3]string for a
	// board.
	elemOf := func(typ types.Type) (types.Type, bool) {
		switch seq := types.Unalias(typ).(type) {
		case *types.Slice:
			return seq.Elem(), true
		case *types.Array:
			return seq.Elem(), true
		}
		return nil, false
	}
	rowType, ok := elemOf(argType)
	if !ok {
		return false
	}
	cellType, ok := elemOf(rowType)
	if !ok {
		return false
	}
	basic, ok := types.Unalias(cellType).(*types.Basic)
	if !ok || basic.Info()&(types.IsBoolean|types.IsInteger|types.IsFloat|types.IsString) == 0 {
		return false
	}

	arg = unwrapParens(arg)
	NeedFormatNestedSlice()
	if ident, ok := arg.(*ast.Ident); ok && isPackageGlobalIdent(ident) {
		out.WriteString("{ let __rows = ")
		TranspileExpressionContext(out, arg, LValue)
		WriteBorrowMethod(out, false)
		out.WriteString("; match __rows.as_ref() { Some(rows) => format_nested_slice_values(rows.as_slice()), None => \"[]\".to_string() } }")
		return true
	}
	bare := formatSliceArgumentIsBareValue(arg)
	if bare {
		out.WriteString("{ let __formatted = format_nested_slice_values(&")
	} else {
		out.WriteString("format_nested_slice(&")
	}
	if ident, ok := arg.(*ast.Ident); ok {
		out.WriteString(rustIdentForUseWithCapture(ident))
	} else {
		TranspileExpression(out, arg)
	}
	out.WriteString(")")
	if bare {
		out.WriteString("; __formatted }")
	}
	return true
}

// writeNestedAnySlicePrintArg prints a slice or array of []any, as
// [][]any{{1, "a"}} for rows of a table, the way fmt does: each []any as
// format_any_slice prints it, in brackets of the outer collection's own
// (#343).
func writeNestedAnySlicePrintArg(out *strings.Builder, arg ast.Expr, argType types.Type) bool {
	depth := 0
	typ := argType
	for {
		var elem types.Type
		switch seq := types.Unalias(typ).(type) {
		case *types.Slice:
			elem = seq.Elem()
		case *types.Array:
			elem = seq.Elem()
		default:
			return false
		}
		depth++
		if inner, ok := types.Unalias(elem).(*types.Slice); ok && isEmptyInterfaceType(inner.Elem()) {
			break
		}
		typ = elem
	}
	NeedFormatAnySlice()
	TrackImport("Any")
	var rows func(value string, level int) string
	rows = func(value string, level int) string {
		row := "__any_row_" + strconv.Itoa(level)
		var cell string
		if level == depth {
			var handle strings.Builder
			WriteWrapperPrefix(&handle)
			handle.WriteString(row)
			handle.WriteString(".clone()")
			WriteWrapperSuffix(&handle)
			cell = "{ let __any_row_handle = " + handle.String() + "; format_any_slice(&__any_row_handle) }"
		} else {
			cell = rows(row, level+1)
		}
		return "format!(\"[{}]\", " + value + ".iter().map(|" + row + "| " + cell + ").collect::<Vec<String>>().join(\" \"))"
	}
	// The rows are copied out of the outer handle first, so a String method
	// that reads the outer collection does not wait on the lock printing
	// would hold, as writeMapEntriesCopyMatch does for a map.
	out.WriteString("{ let __any_rows_holder = ")
	writeAnySliceHandleArg(out, arg)
	out.WriteString(".clone(); let __any_rows_copy = { let __any_rows_guard = __any_rows_holder")
	WriteBorrowMethod(out, false)
	out.WriteString("; __any_rows_guard.as_ref().cloned() }; match __any_rows_copy { Some(__any_rows) => ")
	out.WriteString(rows("__any_rows", 1))
	out.WriteString(", None => \"[]\".to_string() } }")
	return true
}

// writeNestedStructArrayPrintArg prints a slice or an array of arrays of
// structs, [2][2]P or [][3]P, the way fmt does: each array in brackets of
// its own, and each struct through its Display, as {:#} for %+v (#345).
// The arrays are bare Rust arrays, which have no Display, so
// format_slice cannot print them. The rows are copied out of the handle
// first, so a String method that reads the collection does not wait on
// the lock printing would hold; an array is copied as Go copies it.
func writeNestedStructArrayPrintArg(out *strings.Builder, arg ast.Expr, argType types.Type) bool {
	if argType == nil {
		return false
	}
	if _, named := types.Unalias(argType).(*types.Named); named {
		return false
	}
	var outerElem types.Type
	outerIsArray := false
	switch seq := types.Unalias(argType).(type) {
	case *types.Slice:
		outerElem = seq.Elem()
	case *types.Array:
		outerElem, outerIsArray = seq.Elem(), true
	default:
		return false
	}
	depth := 1
	cell := outerElem
	for {
		array, ok := types.Unalias(cell).(*types.Array)
		if !ok {
			break
		}
		depth++
		cell = array.Elem()
	}
	if depth < 2 {
		return false
	}
	if _, ok := types.Unalias(cell).Underlying().(*types.Struct); !ok {
		return false
	}
	cellFormat := "{}"
	if printArgPlusV {
		cellFormat = "{:#}"
	}
	TrackImport("Display")
	var rows func(value string, level int) string
	rows = func(value string, level int) string {
		row := "__struct_row_" + strconv.Itoa(level)
		var item string
		if level == depth {
			item = "format!(\"" + cellFormat + "\", " + row + ")"
		} else {
			item = rows(row, level+1)
		}
		return "format!(\"[{}]\", " + value + ".iter().map(|" + row + "| " + item + ").collect::<Vec<String>>().join(\" \"))"
	}
	arg = unwrapParens(arg)
	out.WriteString("{ let __struct_rows_holder = ")
	if formatSliceArgumentIsBareValue(arg) {
		WriteWrapperPrefix(out)
		TranspileExpression(out, arg)
		out.WriteString(".clone()")
		WriteWrapperSuffix(out)
	} else {
		TranspileExpressionContext(out, arg, LValue)
		out.WriteString(".clone()")
	}
	out.WriteString("; let __struct_rows_copy = { let __struct_rows_guard = __struct_rows_holder")
	WriteBorrowMethod(out, false)
	if outerIsArray {
		// An array is copied into the print argument as Go copies it, each
		// struct by its value, so a String method that writes the array
		// does not change what prints. A slice shares its elements, in Go
		// too.
		var copyRows func(value string, level int) string
		copyRows = func(value string, level int) string {
			item := "__struct_copy_" + strconv.Itoa(level)
			inner := item + ".__go_value_clone()"
			if level < depth {
				inner = copyRows(item, level+1)
			}
			return value + ".each_ref().map(|" + item + "| " + inner + ")"
		}
		out.WriteString("; __struct_rows_guard.as_ref().map(|__struct_rows_src| ")
		out.WriteString(copyRows("__struct_rows_src", 1))
		out.WriteString(") }; match __struct_rows_copy { Some(__struct_rows) => ")
	} else {
		out.WriteString("; __struct_rows_guard.as_ref().cloned() }; match __struct_rows_copy { Some(__struct_rows) => ")
	}
	out.WriteString(rows("__struct_rows", 1))
	out.WriteString(", None => \"[]\".to_string() } }")
	return true
}

func writeTrackedRangeSlicePrintArg(out *strings.Builder, arg ast.Expr) bool {
	ident, ok := arg.(*ast.Ident)
	if !ok {
		return false
	}
	varType, isRangeVar := rangeLoopVars[ident.Name]
	if !isRangeVar || !strings.HasPrefix(varType, "&Vec<") {
		return false
	}
	NeedFormatSlice()
	TrackImport("Display")
	out.WriteString("format_slice_values(")
	out.WriteString(RustIdentForUse(ident))
	out.WriteString(")")
	return true
}

func writeNoTypeInfoPrintArg(out *strings.Builder, arg ast.Expr) bool {
	if call, ok := arg.(*ast.CallExpr); ok && callReturnsSliceBySyntax(call) {
		NeedFormatSlice()
		TrackImport("Display")
		out.WriteString("format_slice(&")
		TranspileExpression(out, call)
		out.WriteString(")")
		return true
	}
	if sel, ok := arg.(*ast.SelectorExpr); ok {
		if writeNoTypeInfoSelectorStdlibInterfacePrintArg(out, sel) {
			return true
		}
		if writeNoTypeInfoSelectorCollectionPrintArg(out, sel) {
			return true
		}
	}
	ident, ok := arg.(*ast.Ident)
	if !ok {
		return false
	}
	name := RustIdentForUse(ident)
	if renamed, ok := captureRenameForIdent(ident); ok {
		name = RustLocalIdent(renamed)
	}
	if kind, ok := localCollectionKind(ident); ok {
		switch kind {
		case "slice":
			NeedFormatSlice()
			TrackImport("Display")
			out.WriteString("format_slice(&")
			out.WriteString(name)
			out.WriteString(")")
			return true
		case "map":
			NeedFormatMap()
			TrackImport("Display")
			TrackImport("Ord")
			out.WriteString("format_map(&")
			out.WriteString(name)
			out.WriteString(")")
			return true
		}
	}
	if varType, isRangeVar := rangeLoopVars[ident.Name]; isRangeVar {
		if varType == "ref_value" || strings.HasPrefix(varType, "&") {
			return writeOwnedRangeValue(out, ident)
		}
		if isWrappedRangeVarType(varType) {
			out.WriteString("(*")
			out.WriteString(name)
			WriteBorrowMethod(out, false)
			out.WriteString(".as_ref().unwrap())")
			return true
		}
		out.WriteString(name)
		return true
	}
	if ident.Name == "_" || ident.Name == "nil" || ident.Name == "true" || ident.Name == "false" || isConstIdent(ident) || isLocalConstantIdent(ident) || isVarBare(ident.Name) {
		return false
	}
	out.WriteString("(*")
	out.WriteString(name)
	WriteBorrowMethod(out, false)
	out.WriteString(".as_ref().unwrap())")
	return true
}

func writeNoTypeInfoSelectorStdlibInterfacePrintArg(out *strings.Builder, sel *ast.SelectorExpr) bool {
	fieldType, ok := syntaxSelectorFieldType(sel)
	if !ok {
		return false
	}
	if _, ok := externalStdlibInterfaceTypeExpr(fieldType); !ok {
		return false
	}
	out.WriteString("format!(\"{}\", (*")
	TranspileExpressionContext(out, sel, LValue)
	WriteBorrowMethod(out, false)
	out.WriteString(".as_ref().unwrap()))")
	return true
}

func writeNoTypeInfoSelectorCollectionPrintArg(out *strings.Builder, sel *ast.SelectorExpr) bool {
	fieldType, ok := syntaxSelectorFieldType(sel)
	if !ok {
		return false
	}
	arrayType, ok := fieldType.(*ast.ArrayType)
	if !ok {
		return false
	}
	NeedFormatSlice()
	TrackImport("Display")
	helper := "format_slice"
	if _, ok := arrayType.Elt.(*ast.StarExpr); ok {
		NeedFormatSliceWrappedValues()
		helper = "format_slice_wrapped"
	}
	out.WriteString(helper)
	out.WriteString("(&")
	TranspileExpressionContext(out, sel, LValue)
	out.WriteString(")")
	return true
}

func syntaxSelectorFieldType(sel *ast.SelectorExpr) (ast.Expr, bool) {
	structType, ok := syntaxStructTypeNameForSelectorBase(sel.X)
	if !ok {
		if ident, identOK := sel.X.(*ast.Ident); identOK && isCurrentReceiverIdent(ident) {
			structType = currentReceiverType
			ok = true
		}
	}
	if !ok {
		return nil, false
	}
	fieldInfo := resolveFieldAccess(structType, sel.Sel.Name)
	if !fieldInfo.Found {
		return nil, false
	}
	fieldOwner := structType
	if fieldInfo.IsPromoted && len(fieldInfo.EmbeddedPath) > 0 {
		fieldOwner = fieldInfo.EmbeddedPath[len(fieldInfo.EmbeddedPath)-1]
	}
	structDef := structDefs[fieldOwner]
	if structDef == nil {
		return nil, false
	}
	fieldType, ok := structDef.FieldTypes[sel.Sel.Name]
	return fieldType, ok
}

func callReturnsSliceBySyntax(call *ast.CallExpr) bool {
	resultType := callSingleReturnTypeExpr(call)
	arrayType, ok := resultType.(*ast.ArrayType)
	return ok && arrayType.Len == nil
}

func writeFormatSliceCall(out *strings.Builder, arg ast.Expr, wrappedHelper string, valuesHelper string) {
	writeFormatSliceCallWith(out, arg, wrappedHelper, valuesHelper, "")
}

// writeFormatSliceCallWith is writeFormatSliceCall with one more argument
// for the helper, when extra is not empty.
func writeFormatSliceCallWith(out *strings.Builder, arg ast.Expr, wrappedHelper string, valuesHelper string, extra string) {
	closing := ")"
	if extra != "" {
		closing = ", " + extra + ")"
	}
	if ident, ok := arg.(*ast.Ident); ok {
		if _, isRangeVar := rangeLoopVars[ident.Name]; isRangeVar {
			out.WriteString(valuesHelper)
			out.WriteString("(")
			out.WriteString(RustIdentForUse(ident))
			out.WriteString(closing)
			return
		}
		out.WriteString(wrappedHelper)
		out.WriteString("(&")
		writeCollectionFormatHandleIdent(out, ident)
		out.WriteString(closing)
		return
	}
	if formatSliceArgumentIsBareValue(arg) {
		out.WriteString(valuesHelper)
		out.WriteString("(&")
		TranspileExpression(out, arg)
		out.WriteString(closing)
		return
	}
	out.WriteString(wrappedHelper)
	out.WriteString("(&")
	TranspileExpression(out, arg)
	out.WriteString(closing)
}

// writeSliceOfMapsPrintArg prints a slice of maps, []map[string]int, as fmt
// does: [map[a:1] map[]]. The slice holds its maps bare, and a bare map has
// no Display of its own, so each one is printed through a cell of its own.
func writeSliceOfMapsPrintArg(out *strings.Builder, arg ast.Expr, elemType types.Type) bool {
	typeInfo := GetTypeInfo()
	if typeInfo == nil || !(typeInfo.IsSlice(arg) || typeInfo.IsArray(arg)) {
		return false
	}
	nilText, ok := bareMapInSlicePrints(elemType)
	if !ok {
		return false
	}
	if ident, ok := unwrapParens(arg).(*ast.Ident); ok {
		if _, isRangeVar := rangeLoopVars[ident.Name]; isRangeVar {
			return false
		}
	}
	NeedFormatMap()
	TrackImport("Display")
	TrackImport("Ord")
	out.WriteString("{ let __maps = ")
	if _, named := types.Unalias(typeInfo.GetType(arg)).(*types.Named); named && !formatSliceArgumentIsBareValue(arg) {
		// A defined slice or array of maps, type Tables [1]map[string]int,
		// is a newtype over the collection's cell; the maps are in that
		// cell (#359).
		if lit, ok := unwrapParens(arg).(*ast.CompositeLit); ok {
			// A literal is the newtype itself, not a cell around it.
			out.WriteString("{ let __named_inner = Some((")
			TranspileExpression(out, lit)
			out.WriteString(").0.clone()); match __named_inner { Some(__inner) => { let __inner_guard = __inner")
		} else {
			out.WriteString("{ let __named_holder = ")
			if ident, ok := unwrapParens(arg).(*ast.Ident); ok {
				writeCollectionFormatHandleIdent(out, ident)
				out.WriteString(".clone()")
			} else {
				TranspileExpression(out, arg)
			}
			out.WriteString("; let __named_inner = { let __named_guard = __named_holder")
			WriteBorrowMethod(out, false)
			out.WriteString("; __named_guard.as_ref().map(|__named| __named.0.clone()) }; match __named_inner { Some(__inner) => { let __inner_guard = __inner")
		}
		WriteBorrowMethod(out, false)
		out.WriteString("; __inner_guard.as_ref().map(|__v| __v.to_vec()).unwrap_or_default() }, None => Default::default() } }")
	} else if ident, ok := unwrapParens(arg).(*ast.Ident); ok {
		out.WriteString("(*")
		writeCollectionFormatHandleIdent(out, ident)
		WriteBorrowMethod(out, false)
		out.WriteString(").as_ref().map(|__v| __v.to_vec()).unwrap_or_default()")
	} else if formatSliceArgumentIsBareValue(arg) {
		if _, named := types.Unalias(typeInfo.GetType(arg)).(*types.Named); named {
			// A defined slice of maps read out of a field, r.S, is the
			// newtype's value: the maps are in its cell.
			out.WriteString("{ let __named_value = ")
			TranspileExpression(out, arg)
			out.WriteString("; let __inner_guard = __named_value.0")
			WriteBorrowMethod(out, false)
			out.WriteString("; __inner_guard.as_ref().map(|__v| __v.to_vec()).unwrap_or_default() }")
		} else {
			TranspileExpression(out, arg)
			out.WriteString(".clone()")
		}
	} else {
		out.WriteString("(*(")
		TranspileExpression(out, arg)
		out.WriteString(")")
		WriteBorrowMethod(out, false)
		out.WriteString(").as_ref().map(|__v| __v.to_vec()).unwrap_or_default()")
	}
	out.WriteString("; format!(\"[{}]\", __maps.iter().map(|__m| ")
	writeBareMapInSliceFormat(out, nilText)
	out.WriteString(").collect::<Vec<_>>().join(\" \")) }")
	return true
}

// The maps are copied out as a Vec, which has a Default for a nil slice where
// a long array has none.
//
// writeSliceOfMapsDisplay writes the fmt form of the slice or array of maps
// whose handle writeHandle writes, as a struct field prints it: each element,
// the map's handle (#318), through format_map.
func writeSliceOfMapsDisplay(out *strings.Builder, writeHandle func(), nilText string) {
	NeedFormatMap()
	TrackImport("Display")
	TrackImport("Ord")
	out.WriteString("{ let __maps = (*")
	writeHandle()
	WriteBorrowMethod(out, false)
	out.WriteString(").as_ref().map(|__v| __v.to_vec()).unwrap_or_default(); format!(\"[{}]\", __maps.iter().map(|__m| ")
	writeBareMapInSliceFormat(out, nilText)
	out.WriteString(").collect::<Vec<_>>().join(\" \")) }")
}

// bareMapInSlicePrints reports whether a map of type elemType held bare in a
// slice prints through format_map: an unnamed map of numbers, strings, bools,
// slices of those, or structs of the program. The text is what a nil value
// in the map prints as, [] for a slice, and empty when format_map is used.
// A defined map element, type M map[string]int, is a newtype with a Display
// of its own, which the slice formatter already uses.
func bareMapInSlicePrints(elemType types.Type) (string, bool) {
	if elemType == nil || typeHasGoStringMethod(elemType) {
		return "", false
	}
	m, ok := types.Unalias(elemType).(*types.Map)
	if !ok || typeHasGoStringMethod(m.Elem()) {
		return "", false
	}
	switch value := types.Unalias(m.Elem()).(type) {
	case *types.Basic:
		return "", value.Info()&(types.IsBoolean|types.IsInteger|types.IsFloat|types.IsString) != 0
	case *types.Slice:
		basic, ok := types.Unalias(value.Elem()).(*types.Basic)
		return "[]", ok && basic.Info()&(types.IsBoolean|types.IsInteger|types.IsFloat|types.IsString) != 0
	case *types.Named:
		_, isStruct := value.Underlying().(*types.Struct)
		return "", isStruct && typeNeedsGoValueClone(value)
	}
	return "", false
}

// writeBareMapInSliceFormat writes the format of __m, a map held in a slice,
// which is the map's handle, as format_map takes it.
func writeBareMapInSliceFormat(out *strings.Builder, nilText string) {
	// __m is the element, the map's handle (#318); a nil one prints map[].
	if nilText != "" {
		out.WriteString("format_map_nil(__m, \"" + nilText + "\")")
		return
	}
	out.WriteString("format_map(__m)")
}

// mapValuesAreSlicesOfMaps reports whether mapType is a map whose values are
// slices of maps that print through format_map, map[string][]map[string]int,
// and the text a nil value of an inner map prints as.
func mapValuesAreSlicesOfMaps(mapType types.Type) (string, bool) {
	if mapType == nil {
		return "", false
	}
	m, ok := types.Unalias(mapType).Underlying().(*types.Map)
	if !ok || typeHasGoStringMethod(m.Elem()) {
		return "", false
	}
	slice, ok := types.Unalias(m.Elem()).(*types.Slice)
	if !ok {
		return "", false
	}
	return bareMapInSlicePrints(slice.Elem())
}

// writeMapOfSlicesOfMapsDisplay prints a map whose values are slices of maps
// as fmt does, map[a:[map[x:1] map[]]], in key order. Each value is the cell
// of a slice that holds its maps bare; a nil slice prints as [].
func writeMapOfSlicesOfMapsDisplay(out *strings.Builder, writeHandle func(), nilText string) {
	NeedGoDisplayValue()
	NeedFormatMap()
	TrackImport("Display")
	TrackImport("Ord")
	out.WriteString("{ let __map_holder = ")
	writeHandle()
	writeMapEntriesCopyMatch(out)
	out.WriteString("format!(\"map[{}]\", __map.iter().map(|(__k, __v)| { let __maps = (*__v")
	WriteBorrowMethod(out, false)
	out.WriteString(").clone().unwrap_or_default(); format!(\"{}:[{}]\", go_display_value(__k), __maps.iter().map(|__m| ")
	writeBareMapInSliceFormat(out, nilText)
	out.WriteString(").collect::<Vec<_>>().join(\" \")) }).collect::<Vec<_>>().join(\" \")), None => \"map[]\".to_string() } }")
}

// mapValuesAreAnySlices reports whether mapType is a map of an unnamed []any,
// map[string][]any for a row of values under each key.
func mapValuesAreAnySlices(mapType types.Type) bool {
	m, ok := types.Unalias(mapType).Underlying().(*types.Map)
	if !ok {
		return false
	}
	slice, ok := types.Unalias(m.Elem()).(*types.Slice)
	return ok && isEmptyInterfaceType(slice.Elem())
}

// writeMapOfAnySlicesDisplay prints a map of []any as fmt does,
// map[k:[1 x]], in key order: each value is the handle of its []any, which
// format_any_slice takes (#343).
func writeMapOfAnySlicesDisplay(out *strings.Builder, writeHandle func(), arrayKeyText string) {
	NeedGoDisplayValue()
	NeedFormatMap()
	// An array key, map[[1]int][]any, prints as the array does: arrayKeyText
	// is the expression that prints the key __k when it is not empty.
	keyText := "go_display_value(__k)"
	if arrayKeyText != "" {
		NeedFormatSlice()
		keyText = arrayKeyText
	}
	NeedFormatAnySlice()
	TrackImport("Any")
	TrackImport("Display")
	TrackImport("Ord")
	out.WriteString("{ let __map_holder = ")
	writeHandle()
	writeMapEntriesCopyMatch(out)
	out.WriteString("format!(\"map[{}]\", __map.iter().map(|(__k, __v)| format!(\"{}:{}\", ")
	out.WriteString(keyText)
	out.WriteString(", format_any_slice(__v))).collect::<Vec<_>>().join(\" \")), None => \"map[]\".to_string() } }")
}

func writeCollectionFormatHandleIdent(out *strings.Builder, ident *ast.Ident) {
	// A closure that a defer or go statement runs reads the variable
	// through the clone it captured.
	if renamed, ok := captureRenameForIdent(ident); ok {
		out.WriteString(RustLocalIdent(renamed))
		return
	}
	out.WriteString(RustIdentForUse(ident))
	if isPackageGlobalIdent(ident) {
		// Single-threaded package globals use GoGlobal rather than the ordinary
		// Rc<RefCell<Option<T>>> collection handle. Cloning produces the handle
		// expected by the formatter. In concurrent mode the global dereferences
		// to Arc<GoCell<Option<T>>>, whose clone is the same shared handle.
		out.WriteString(".clone()")
	}
}

func transpileFmtSprintf(out *strings.Builder, call *ast.CallExpr) {
	// fmt.Sprintf returns a string, which needs to be wrapped
	WriteWrapperPrefix(out)
	out.WriteString("format!")
	out.WriteString("(")

	var skipIndices []int
	var charIndices []int
	var stringIndices []int
	var typeNameIndices []int
	var unicodeIndices []int
	var pointerIndices []int
	hexFormats := make(map[int]string)
	var plusVArgs map[int]bool
	var argVerbs map[int]byte
	if len(call.Args) > 0 {
		// First arg is the format string
		if literal, ok := expandedFormat(call, 0); ok {
			// Convert Go format verbs to Rust and get skip indices
			format, skips, chars, typeNames, unicodes, pointers, hexes, strs := convertFormatStringWithSkips(literal)
			plusVArgs = formatPlusVArgIndices(literal)
			argVerbs = formatArgVerbs(literal)
			skipIndices = skips
			charIndices = chars
			typeNameIndices = typeNames
			unicodeIndices = unicodes
			pointerIndices = pointers
			hexFormats = hexes
			stringIndices = strs
			if NeedsConcurrentWrapper() {
				// The arguments are written first, so that each can be
				// formatted on its own; see formatArgsEachInOwnFormat.
				var args []string
				for i := 1; i < len(call.Args); i++ {
					if slices.Contains(skipIndices, i-1) {
						continue
					}
					var arg strings.Builder
					withPrintArgPlusVVerb(plusVArgs[i-1], argVerbs[i-1], func() {
						transpileFormatArg(&arg, call.Args[i], i-1, charIndices, typeNameIndices, unicodeIndices, pointerIndices, hexFormats, stringIndices)
					})
					args = append(args, arg.String())
				}
				if outer, wrapped, ok := formatArgsEachInOwnFormat(format, args); ok {
					out.WriteString(outer)
					for _, arg := range wrapped {
						out.WriteString(", ")
						out.WriteString(arg)
					}
					out.WriteString("))))")
					return
				}
			}
			out.WriteString(format)
		} else {
			out.WriteString("\"{}\"")
			out.WriteString(", ")
			writeRuntimeFormatCall(out, call.Args[0], call.Args[1:], call.Ellipsis.IsValid(), false)
			out.WriteString(")")
			WriteWrapperSuffix(out)
			return
		}

		// Rest of the arguments, skipping those no longer needed
		for i := 1; i < len(call.Args); i++ {
			// Check if this argument index should be skipped (0-based in skipIndices)
			shouldSkip := false
			for _, skipIdx := range skipIndices {
				if skipIdx == i-1 { // i-1 because format string is arg 0
					shouldSkip = true
					break
				}
			}
			if !shouldSkip {
				out.WriteString(", ")
				withPrintArgPlusVVerb(plusVArgs[i-1], argVerbs[i-1], func() {
					transpileFormatArg(out, call.Args[i], i-1, charIndices, typeNameIndices, unicodeIndices, pointerIndices, hexFormats, stringIndices)
				})
			}
		}
	}

	out.WriteString("))))")
}

func transpileFmtErrorf(out *strings.Builder, call *ast.CallExpr) {
	TrackImport("Error")
	// %w keeps the error it formats, for errors.Is, errors.As and
	// errors.Unwrap: the result wraps it.
	var wrapped strings.Builder
	wraps := false
	wrapArgs := map[int]bool{}
	if len(call.Args) > 0 && !call.Ellipsis.IsValid() {
		// The format may be formatted at run time ("%q: %w"); its verbs are
		// still known now.
		if literal, ok := translationTimeFormat(call.Args[0]); ok {
			for _, index := range formatVerbArgIndices(literal, 'w') {
				wrapArgs[index] = true
				if index+1 >= len(call.Args) {
					continue
				}
				if wraps {
					wrapped.WriteString(", ")
				}
				if !writeGoErrorOptionValue(&wrapped, call.Args[index+1]) {
					wrapped.WriteString("None")
				}
				wraps = true
			}
		}
	}
	WriteWrapperPrefix(out)
	if wraps {
		NeedGoErrorChain()
		out.WriteString("go_error_wrap(format!")
	} else {
		out.WriteString(rustErrorFromTextStart() + "format!")
	}
	out.WriteString("(")

	var skipIndices []int
	var charIndices []int
	var stringIndices []int
	var typeNameIndices []int
	var unicodeIndices []int
	var pointerIndices []int
	hexFormats := make(map[int]string)
	var plusVArgs map[int]bool
	var argVerbs map[int]byte
	if len(call.Args) > 0 {
		// First arg is the format string
		literalFormat := false
		literalFormatText := ""
		if literal, ok := expandedFormat(call, 0); ok {
			// Convert Go format verbs to Rust
			format, skips, chars, typeNames, unicodes, pointers, hexes, strs := convertFormatStringWithSkips(literal)
			plusVArgs = formatPlusVArgIndices(literal)
			argVerbs = formatArgVerbs(literal)
			skipIndices = skips
			charIndices = chars
			typeNameIndices = typeNames
			unicodeIndices = unicodes
			pointerIndices = pointers
			hexFormats = hexes
			stringIndices = strs
			literalFormatText = format
			literalFormat = true
		} else {
			out.WriteString("\"{}\", ")
			writeRuntimeFormatCall(out, call.Args[0], call.Args[1:], call.Ellipsis.IsValid(), true)
		}

		// Rest of the arguments
		if literalFormat {
			var args []string
			for i := 1; i < len(call.Args); i++ {
				shouldSkip := false
				for _, skipIdx := range skipIndices {
					if skipIdx == i-1 {
						shouldSkip = true
						break
					}
				}
				if shouldSkip {
					continue
				}
				var arg strings.Builder
				var nilWrapped strings.Builder
				if wrapArgs[i-1] && writeGoErrorOptionValue(&nilWrapped, call.Args[i]) {
					// %w of a nil error prints as Go prints it.
					arg.WriteString("match ")
					arg.WriteString(nilWrapped.String())
					arg.WriteString(" { Some(__wrapped) => format!(\"{}\", __wrapped), None => \"%!w(<nil>)\".to_string() }")
				} else {
					withPrintArgPlusVVerb(plusVArgs[i-1], argVerbs[i-1], func() {
						transpileFormatArg(&arg, call.Args[i], i-1, charIndices, typeNameIndices, unicodeIndices, pointerIndices, hexFormats, stringIndices)
					})
				}
				args = append(args, arg.String())
			}
			if NeedsConcurrentWrapper() {
				// Each argument in a format! of its own, as Sprintf's
				// are: two that lock one value, as m.cols and o.cols do
				// when m and o are one struct, would wait on each other
				// in a single macro (formatArgsEachInOwnFormat).
				if outer, each, ok := formatArgsEachInOwnFormat(literalFormatText, args); ok {
					literalFormatText, args = outer, each
				}
			}
			out.WriteString(literalFormatText)
			for _, arg := range args {
				out.WriteString(", ")
				out.WriteString(arg)
			}
		}
	}

	if wraps {
		out.WriteString("), vec![")
		out.WriteString(wrapped.String())
		out.WriteString("])")
	} else {
		out.WriteString(")" + rustErrorFromTextEnd())
	}
	WriteWrapperSuffix(out)
}

// formatVerbArgIndices returns the arguments of a literal format that the
// verb formats, counted as convertFormatStringWithSkips counts them.
func formatVerbArgIndices(format string, verb byte) []int {
	var indices []int
	argIndex := 0
	for i := 0; i < len(format); i++ {
		if format[i] != '%' {
			continue
		}
		if i+1 < len(format) && format[i+1] == '%' {
			i++
			continue
		}
		j := i + 1
		for j < len(format) && strings.IndexByte("+-# 0123456789.", format[j]) >= 0 {
			j++
		}
		if j >= len(format) {
			break
		}
		if format[j] == verb {
			indices = append(indices, argIndex)
		}
		argIndex++
		i = j
	}
	return indices
}

func transpileErrorsNew(out *strings.Builder, call *ast.CallExpr) {
	WriteWrapperPrefix(out)
	out.WriteString(rustErrorFromTextStart())

	if len(call.Args) > 0 {
		// The argument is the error message
		if lit, ok := call.Args[0].(*ast.BasicLit); ok && lit.Kind == token.STRING {
			// String literal - already has quotes
			out.WriteString(RustStringLiteral(lit.Value))
			out.WriteString(".to_string()")
		} else {
			writeOwnedStringStdlibArg(out, call.Args[0])
		}
	}

	out.WriteString(rustErrorFromTextEnd())
	WriteWrapperSuffix(out)
}

func transpileFlagString(out *strings.Builder, call *ast.CallExpr) {
	WriteWrapperPrefix(out)
	if len(call.Args) > 1 {
		writeOwnedStringStdlibArg(out, call.Args[1])
	} else {
		out.WriteString("String::new()")
	}
	WriteWrapperSuffix(out)
}

func transpileFlagParse(out *strings.Builder, call *ast.CallExpr) {
	out.WriteString("()")
}

func transpileOsRemove(out *strings.Builder, call *ast.CallExpr) {
	TrackImport("Error")
	out.WriteString("{ let __path = ")
	if len(call.Args) > 0 {
		writeOwnedStringStdlibArg(out, call.Args[0])
	} else {
		out.WriteString("String::new()")
	}
	out.WriteString("; match std::fs::remove_file(&__path) { Ok(()) => ")
	writeTypedErrorNone(out)
	out.WriteString(", Err(e) => ")
	WriteWrapperPrefix(out)
	out.WriteString(rustErrorFromText("e"))
	WriteWrapperSuffix(out)
	out.WriteString(" } }")
}

// elemPtrVarInfo is the variable info of a variable that holds a pointer to
// a slice or array element.
func elemPtrVarInfo(name string) (*VarInfo, bool) {
	if info, ok := sliceElemPtrVarInfo(name); ok {
		return info, true
	}
	return arrayElemPtrVarInfo(name)
}

func writeAtomicTarget(out *strings.Builder, expr ast.Expr) {
	// A pointer variable, parameter or field is the handle of the value it
	// points to; reading it as a value would read the int instead.
	if typeInfo := GetTypeInfo(); typeInfo != nil && typeInfo.IsPointer(expr) {
		switch e := unwrapParens(expr).(type) {
		case *ast.Ident:
			// A variable holding a pointer to a slice or array element
			// is the element pointer, or an Option of one; the operation
			// works on the element (#516).
			if info, ok := elemPtrVarInfo(e.Name); ok {
				TranspileExpressionContext(out, e, LValue)
				if info.WrapLevel == WrapOption {
					out.WriteString(".as_ref().unwrap()")
				}
				out.WriteString(".clone()")
				return
			}
			if !isGoPtrIdent(e) {
				writePointerHandleExpression(out, e)
				return
			}
		case *ast.SelectorExpr:
			writePointerHandleExpression(out, e)
			return
		}
	}
	TranspileExpression(out, expr)
}

func transpileAtomicLoadInt64(out *strings.Builder, call *ast.CallExpr) {
	if len(call.Args) < 1 {
		out.WriteString("/* ERROR: atomic.LoadInt64 requires pointer */ unimplemented!()")
		return
	}

	WriteWrapperPrefix(out)
	out.WriteString("{ let __target = ")
	writeAtomicTarget(out, call.Args[0])
	out.WriteString("; ")
	writeAtomicIntLoad(out)
	out.WriteString(" }")
	WriteWrapperSuffix(out)
}

func transpileAtomicLoadUint32(out *strings.Builder, call *ast.CallExpr) {
	if len(call.Args) < 1 {
		out.WriteString("/* ERROR: atomic.LoadUint32 requires pointer */ unimplemented!()")
		return
	}

	WriteWrapperPrefix(out)
	out.WriteString("{ let __target = ")
	writeAtomicTarget(out, call.Args[0])
	out.WriteString("; ")
	writeAtomicIntLoad(out)
	out.WriteString(" }")
	WriteWrapperSuffix(out)
}

func transpileAtomicStoreUint32(out *strings.Builder, call *ast.CallExpr) {
	if len(call.Args) < 2 {
		out.WriteString("/* ERROR: atomic.StoreUint32 requires pointer and value */ unimplemented!()")
		return
	}

	out.WriteString("{ let __target = ")
	writeAtomicTarget(out, call.Args[0])
	out.WriteString("; let __stored = ")
	writeNumericConversionValue(out, call.Args[1])
	out.WriteString(" as u32; ")
	writeAtomicIntUpdate(out, "*__value = __stored;", "*__guard.as_mut().unwrap() = __stored;")
	out.WriteString(" }")
}

func transpileAtomicLoadPointer(out *strings.Builder, call *ast.CallExpr) {
	if len(call.Args) < 1 {
		out.WriteString("/* ERROR: atomic.LoadPointer requires pointer */ unimplemented!()")
		return
	}

	trackWrapperImports()
	out.WriteString("{ let __target = ")
	writeAtomicTarget(out, call.Args[0])
	if NeedsConcurrentWrapper() {
		out.WriteString("; let __guard = __target.lock().unwrap(); Arc::new(")
		out.WriteString(GetInnerWrapperType())
		out.WriteString("::new((*__guard).clone())) }")
	} else {
		out.WriteString("; let __guard = __target.borrow(); Rc::new(RefCell::new((*__guard).clone())) }")
	}
}

func transpileAtomicStorePointer(out *strings.Builder, call *ast.CallExpr) {
	if len(call.Args) < 2 {
		out.WriteString("/* ERROR: atomic.StorePointer requires pointer and value */ unimplemented!()")
		return
	}

	out.WriteString("{ let __target = ")
	writeAtomicTarget(out, call.Args[0])
	out.WriteString("; let __stored = ")
	writeAtomicStorePointerValue(out, call.Args[1])
	if NeedsConcurrentWrapper() {
		out.WriteString("; *__target.lock().unwrap() = __stored; }")
	} else {
		out.WriteString("; *__target.borrow_mut() = __stored; }")
	}
}

func writeAtomicStorePointerValue(out *strings.Builder, value ast.Expr) {
	if ident, ok := value.(*ast.Ident); ok && ident.Name == "nil" {
		out.WriteString("None")
		return
	}

	out.WriteString("{ let __value = ")
	TranspileExpressionContext(out, value, LValue)
	if NeedsConcurrentWrapper() {
		out.WriteString("; let __guard = __value.lock().unwrap(); (*__guard).clone() }")
	} else {
		out.WriteString("; let __guard = __value.borrow(); (*__guard).clone() }")
	}
}

func writeReflectString(out *strings.Builder, value string) {
	WriteWrapperPrefix(out)
	out.WriteString(strconv.Quote(value))
	out.WriteString(".to_string()")
	WriteWrapperSuffix(out)
}

func transpileReflectTypeOf(out *strings.Builder, call *ast.CallExpr) {
	if len(call.Args) == 0 {
		out.WriteString("/* ERROR: reflect.TypeOf requires a value */ unimplemented!()")
		return
	}

	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		out.WriteString("/* ERROR: Type information required for reflect.TypeOf */ unimplemented!()")
		return
	}

	typ := typeInfo.GetType(call.Args[0])
	if typ == nil {
		out.WriteString("/* ERROR: Type information required for reflect.TypeOf */ unimplemented!()")
		return
	}

	st := typeInfo.GetStructType(call.Args[0])
	NeedReflect()
	WriteWrapperPrefix(out)
	writeGoReflectTypeLiteral(out, typ, st)
	WriteWrapperSuffix(out)
}

func transpileReflectValueOf(out *strings.Builder, call *ast.CallExpr) {
	if len(call.Args) != 1 {
		out.WriteString("/* ERROR: reflect.ValueOf requires one value */ unimplemented!()")
		return
	}

	valueType, st, ok := reflectValueOfStructPointerType(call.Args[0])
	if !ok {
		NeedReflect()
		WriteWrapperPrefix(out)
		writeUnsupportedGoReflectValueLiteral(out, "reflect.ValueOf requires statically known pointer-to-struct type")
		WriteWrapperSuffix(out)
		return
	}

	NeedReflect()
	out.WriteString("{ let __reflect_target = ")
	if !writeReflectValueTargetHandle(out, call.Args[0]) {
		out.WriteString("unimplemented!(\"reflect.ValueOf requires pointer-compatible struct value\")")
	}
	out.WriteString("; ")
	WriteWrapperPrefix(out)
	writeGoReflectValueLiteral(out, valueType, st, "__reflect_target")
	WriteWrapperSuffix(out)
	out.WriteString(" }")
}

func reflectValueOfStructPointerType(arg ast.Expr) (types.Type, *types.Struct, bool) {
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		return nil, nil, false
	}
	typ := typeInfo.GetType(arg)
	if typ == nil {
		return nil, nil, false
	}
	ptr, ok := types.Unalias(typ).Underlying().(*types.Pointer)
	if !ok {
		return nil, nil, false
	}
	valueType := types.Unalias(ptr.Elem())
	st, ok := valueType.Underlying().(*types.Struct)
	if !ok {
		return nil, nil, false
	}
	return valueType, st, true
}

func writeReflectValueTargetHandle(out *strings.Builder, arg ast.Expr) bool {
	if writeAlreadyWrappedCallArgument(out, arg) {
		return true
	}
	TranspileExpression(out, arg)
	return true
}

func writeGoReflectTypeLiteral(out *strings.Builder, typ types.Type, st *types.Struct) {
	out.WriteString("GoReflectType { name: ")
	writeReflectString(out, reflectTypeName(typ))
	out.WriteString(", kind: ")
	WriteWrapperPrefix(out)
	writeGoReflectKindValue(out, typ)
	WriteWrapperSuffix(out)
	out.WriteString(", elem: ")
	writeGoReflectElemValue(out, typ)
	out.WriteString(", fields: ")
	WriteWrapperPrefix(out)
	out.WriteString("vec![")
	if st != nil {
		for i := 0; i < st.NumFields(); i++ {
			if i > 0 {
				out.WriteString(", ")
			}
			out.WriteString("GoReflectField { name: ")
			writeReflectString(out, st.Field(i).Name())
			out.WriteString(", tag: ")
			WriteWrapperPrefix(out)
			out.WriteString("GoReflectStructTag { raw: ")
			writeReflectString(out, st.Tag(i))
			out.WriteString(" }")
			WriteWrapperSuffix(out)
			out.WriteString(" }")
		}
	}
	out.WriteString("]")
	WriteWrapperSuffix(out)
	out.WriteString(" }")
}

func writeGoReflectKindValue(out *strings.Builder, typ types.Type) {
	out.WriteString("reflect_Kind(")
	out.WriteString(strconv.Itoa(int(goReflectKindForType(typ))))
	out.WriteString(")")
}

func writeGoReflectElemValue(out *strings.Builder, typ types.Type) {
	elem, ok := goReflectElemType(typ)
	if !ok {
		WriteWrapperOptionPrefix(out)
		out.WriteString("None::<Box<GoReflectType>>")
		WriteWrapperOptionSuffix(out)
		return
	}
	WriteWrapperPrefix(out)
	out.WriteString("Box::new(")
	writeGoReflectTypeLiteral(out, elem, structTypeForReflectType(elem))
	out.WriteString(")")
	WriteWrapperSuffix(out)
}

func goReflectKindForType(typ types.Type) reflect.Kind {
	if typ == nil {
		return reflect.Invalid
	}
	switch t := types.Unalias(typ).Underlying().(type) {
	case *types.Basic:
		switch t.Kind() {
		case types.Bool:
			return reflect.Bool
		case types.Int:
			return reflect.Int
		case types.Int8:
			return reflect.Int8
		case types.Int16:
			return reflect.Int16
		case types.Int32:
			return reflect.Int32
		case types.Int64:
			return reflect.Int64
		case types.Uint:
			return reflect.Uint
		case types.Uint8:
			return reflect.Uint8
		case types.Uint16:
			return reflect.Uint16
		case types.Uint32:
			return reflect.Uint32
		case types.Uint64:
			return reflect.Uint64
		case types.Uintptr:
			return reflect.Uintptr
		case types.Float32:
			return reflect.Float32
		case types.Float64:
			return reflect.Float64
		case types.Complex64:
			return reflect.Complex64
		case types.Complex128:
			return reflect.Complex128
		case types.String:
			return reflect.String
		case types.UnsafePointer:
			return reflect.UnsafePointer
		case types.UntypedBool:
			return reflect.Bool
		case types.UntypedInt:
			return reflect.Int
		case types.UntypedFloat:
			return reflect.Float64
		case types.UntypedComplex:
			return reflect.Complex128
		case types.UntypedString:
			return reflect.String
		default:
			return reflect.Invalid
		}
	case *types.Array:
		return reflect.Array
	case *types.Chan:
		return reflect.Chan
	case *types.Signature:
		return reflect.Func
	case *types.Interface:
		return reflect.Interface
	case *types.Map:
		return reflect.Map
	case *types.Pointer:
		return reflect.Pointer
	case *types.Slice:
		return reflect.Slice
	case *types.Struct:
		return reflect.Struct
	default:
		return reflect.Invalid
	}
}

func goReflectElemType(typ types.Type) (types.Type, bool) {
	if typ == nil {
		return nil, false
	}
	switch t := types.Unalias(typ).Underlying().(type) {
	case *types.Array:
		return t.Elem(), true
	case *types.Chan:
		return t.Elem(), true
	case *types.Map:
		return t.Elem(), true
	case *types.Pointer:
		return t.Elem(), true
	case *types.Slice:
		return t.Elem(), true
	default:
		return nil, false
	}
}

func structTypeForReflectType(typ types.Type) *types.Struct {
	if typ == nil {
		return nil
	}
	st, _ := types.Unalias(typ).Underlying().(*types.Struct)
	return st
}

func writeGoReflectValueLiteral(out *strings.Builder, typ types.Type, st *types.Struct, targetName string) {
	out.WriteString("GoReflectValue { typ: ")
	WriteWrapperPrefix(out)
	writeGoReflectTypeLiteral(out, typ, st)
	WriteWrapperSuffix(out)
	out.WriteString(", fields: ")
	WriteWrapperPrefix(out)
	out.WriteString("vec![")
	if st != nil {
		for i := 0; i < st.NumFields(); i++ {
			if i > 0 {
				out.WriteString(", ")
			}
			writeGoReflectFieldValueLiteral(out, st.Field(i), targetName)
		}
	}
	out.WriteString("]")
	WriteWrapperSuffix(out)
	out.WriteString(", bool_getter: ")
	WriteWrappedNone(out)
	out.WriteString(", bool_setter: ")
	WriteWrappedNone(out)
	out.WriteString(", unsupported: None")
	out.WriteString(" }")
}

func writeUnsupportedGoReflectValueLiteral(out *strings.Builder, message string) {
	out.WriteString("GoReflectValue { typ: ")
	WriteWrapperPrefix(out)
	writeGoReflectTypeLiteral(out, nil, nil)
	WriteWrapperSuffix(out)
	out.WriteString(", fields: ")
	WriteWrapperPrefix(out)
	out.WriteString("vec![]")
	WriteWrapperSuffix(out)
	out.WriteString(", bool_getter: ")
	WriteWrappedNone(out)
	out.WriteString(", bool_setter: ")
	WriteWrappedNone(out)
	out.WriteString(", unsupported: Some(")
	out.WriteString(strconv.Quote(message))
	out.WriteString(")")
	out.WriteString(" }")
}

func writeGoReflectFieldValueLiteral(out *strings.Builder, field *types.Var, targetName string) {
	fieldType := types.Unalias(field.Type())
	fieldStruct, _ := fieldType.Underlying().(*types.Struct)
	out.WriteString("GoReflectValue { typ: ")
	WriteWrapperPrefix(out)
	writeGoReflectTypeLiteral(out, fieldType, fieldStruct)
	WriteWrapperSuffix(out)
	out.WriteString(", fields: ")
	WriteWrapperPrefix(out)
	out.WriteString("vec![]")
	WriteWrapperSuffix(out)
	out.WriteString(", bool_getter: ")
	if reflectFieldIsBool(field) {
		writeGoReflectBoolGetter(out, targetName, ToSnakeCase(field.Name()))
	} else {
		WriteWrappedNone(out)
	}
	out.WriteString(", bool_setter: ")
	if reflectFieldIsBool(field) && field.Exported() {
		writeGoReflectBoolSetter(out, targetName, ToSnakeCase(field.Name()))
	} else {
		WriteWrappedNone(out)
	}
	out.WriteString(", unsupported: None")
	out.WriteString(" }")
}

func reflectFieldIsBool(field *types.Var) bool {
	basic, ok := types.Unalias(field.Type()).Underlying().(*types.Basic)
	return ok && basic.Kind() == types.Bool
}

func writeGoReflectBoolGetter(out *strings.Builder, targetName string, rustField string) {
	WriteWrapperPrefix(out)
	out.WriteString("{ let __field_target = ")
	out.WriteString(targetName)
	out.WriteString(".clone(); Box::new(move || -> bool { let __target_guard = __field_target")
	WriteBorrowMethod(out, false)
	out.WriteString("; let __target_value = __target_guard.as_ref().expect(\"reflect.Value.Bool requires a struct value\"); let __field_value = { let __field_guard = __target_value.")
	out.WriteString(rustField)
	WriteBorrowMethod(out, false)
	out.WriteString("; (*__field_guard.as_ref().unwrap()).clone() }; __field_value }) as GoReflectBoolGetter }")
	WriteWrapperSuffix(out)
}

func writeGoReflectBoolSetter(out *strings.Builder, targetName string, rustField string) {
	WriteWrapperPrefix(out)
	out.WriteString("{ let __field_target = ")
	out.WriteString(targetName)
	out.WriteString(".clone(); Box::new(move |__value: ")
	out.WriteString(GetOuterWrapperType())
	out.WriteString("<")
	out.WriteString(GetInnerWrapperType())
	out.WriteString("<Option<bool>>>| { let __new_value = (*__value")
	WriteBorrowMethod(out, false)
	out.WriteString(".as_ref().unwrap()).clone(); let mut __target_guard = __field_target")
	WriteBorrowMethod(out, true)
	out.WriteString("; let __target_value = __target_guard.as_mut().expect(\"reflect.Value.SetBool requires a settable struct value\"); *__target_value.")
	out.WriteString(rustField)
	WriteBorrowMethod(out, true)
	out.WriteString(" = Some(__new_value); }) as GoReflectBoolSetter }")
	WriteWrapperSuffix(out)
}

// reflectTypeName is the text reflect's Type.String gives typ: package
// names, uint8 for byte, interface {} for any, and a func type's parameters
// without their names.
func reflectTypeName(typ types.Type) string {
	if typ == nil {
		return ""
	}
	return goReflectTypeString(typ)
}

func writeOwnedStringStdlibArg(out *strings.Builder, arg ast.Expr) {
	if lit, ok := arg.(*ast.BasicLit); ok && lit.Kind == token.STRING {
		TranspileExpression(out, lit)
		return
	}
	if isConstantExpression(arg) {
		// A constant string-typed type conversion (e.g. string(rune)) lowers to
		// a wrapped value via TranspileExpression, but this helper must yield a
		// raw owned String so the result is usable as a Rust str Pattern (&str).
		// Unwrap such conversions; other constants (literals, const idents,
		// const arithmetic) already lower to a raw string.
		if call, ok := arg.(*ast.CallExpr); ok {
			if ti := GetTypeInfo(); ti != nil && ti.IsTypeConversion(call) && ti.IsString(arg) && typeConversionEmitsWrappedValue(call) {
				out.WriteString("(*")
				TranspileExpression(out, arg)
				WriteBorrowMethod(out, false)
				out.WriteString(".as_ref().unwrap()).clone()")
				return
			}
		}
		TranspileExpression(out, arg)
		return
	}
	if writeRangeStringValue(out, arg) {
		return
	}
	if paren, ok := arg.(*ast.ParenExpr); ok {
		if typeInfo := GetTypeInfo(); typeInfo != nil && typeInfo.IsString(arg) {
			switch paren.X.(type) {
			case *ast.BinaryExpr, *ast.IndexExpr:
				TranspileExpression(out, arg)
				return
			}
			if isExpressionResultBare(paren.X) {
				TranspileExpression(out, arg)
				return
			}
		}
	}
	if _, ok := arg.(*ast.BinaryExpr); ok {
		if typeInfo := GetTypeInfo(); typeInfo != nil && typeInfo.IsString(arg) {
			TranspileExpression(out, arg)
			return
		}
	}
	if _, ok := arg.(*ast.IndexExpr); ok {
		if typeInfo := GetTypeInfo(); typeInfo != nil && typeInfo.IsString(arg) {
			TranspileExpression(out, arg)
			return
		}
	}
	// A channel holds its strings bare, so <-ch is the String itself.
	if unary, ok := unwrapParens(arg).(*ast.UnaryExpr); ok && unary.Op == token.ARROW {
		if typeInfo := GetTypeInfo(); typeInfo != nil && typeInfo.IsString(arg) {
			TranspileExpression(out, arg)
			return
		}
	}

	out.WriteString("(*")
	TranspileExpressionContext(out, arg, LValue)
	WriteBorrowMethod(out, false)
	out.WriteString(".as_ref().unwrap()).clone()")
}

func writeOwnedStringSliceStdlibArg(out *strings.Builder, arg ast.Expr) {
	out.WriteString("(*")
	TranspileExpressionContext(out, arg, LValue)
	WriteBorrowMethod(out, false)
	out.WriteString(").as_ref().cloned().unwrap_or_default()")
}

func writeStringBinaryResult(out *strings.Builder, call *ast.CallExpr, method string) {
	if len(call.Args) < 2 {
		return
	}
	WriteWrapperPrefix(out)
	out.WriteString("{ let __s = ")
	writeOwnedStringStdlibArg(out, call.Args[0])
	out.WriteString("; let __arg = ")
	writeOwnedStringStdlibArg(out, call.Args[1])
	out.WriteString("; __s.")
	out.WriteString(method)
	out.WriteString("(&__arg) }")
	WriteWrapperSuffix(out)
}

func transpileStringsToUpper(out *strings.Builder, call *ast.CallExpr) {
	if len(call.Args) > 0 {
		WriteWrapperPrefix(out)
		out.WriteString("{ let __s = ")
		writeOwnedStringStdlibArg(out, call.Args[0])
		out.WriteString("; __s.to_uppercase() }")
		WriteWrapperSuffix(out)
	}
}

func transpileStringsToLower(out *strings.Builder, call *ast.CallExpr) {
	if len(call.Args) > 0 {
		WriteWrapperPrefix(out)
		out.WriteString("{ let __s = ")
		writeOwnedStringStdlibArg(out, call.Args[0])
		out.WriteString("; __s.to_lowercase() }")
		WriteWrapperSuffix(out)
	}
}

func transpileStringsTrimSpace(out *strings.Builder, call *ast.CallExpr) {
	if len(call.Args) > 0 {
		WriteWrapperPrefix(out)
		out.WriteString("{ let __s = ")
		writeOwnedStringStdlibArg(out, call.Args[0])
		out.WriteString("; __s.trim().to_string() }")
		WriteWrapperSuffix(out)
	}
}

func transpileStringsTitle(out *strings.Builder, call *ast.CallExpr) {
	if len(call.Args) == 0 {
		return
	}
	WriteWrapperPrefix(out)
	out.WriteString("{ let __s = ")
	writeOwnedStringStdlibArg(out, call.Args[0])
	out.WriteString("; let mut __out = String::new(); let mut __new_word = true; for __ch in __s.chars() { if __ch.is_alphanumeric() { if __new_word { for __upper in __ch.to_uppercase() { __out.push(__upper); } } else { __out.push(__ch); } __new_word = false; } else { __out.push(__ch); __new_word = true; } } __out }")
	WriteWrapperSuffix(out)
}

func transpileStringsContains(out *strings.Builder, call *ast.CallExpr) {
	writeStringBinaryResult(out, call, "contains")
}

func transpileStringsIndex(out *strings.Builder, call *ast.CallExpr) {
	if len(call.Args) < 2 {
		return
	}
	WriteWrapperPrefix(out)
	out.WriteString("{ let __s = ")
	writeOwnedStringStdlibArg(out, call.Args[0])
	out.WriteString("; let __substr = ")
	writeOwnedStringStdlibArg(out, call.Args[1])
	out.WriteString("; __s.find(&__substr).map(|__i| __i as " + rustIntType() + ").unwrap_or(-1) }")
	WriteWrapperSuffix(out)
}

func transpileStringsLastIndex(out *strings.Builder, call *ast.CallExpr) {
	if len(call.Args) < 2 {
		return
	}
	WriteWrapperPrefix(out)
	out.WriteString("{ let __s = ")
	writeOwnedStringStdlibArg(out, call.Args[0])
	out.WriteString("; let __substr = ")
	writeOwnedStringStdlibArg(out, call.Args[1])
	out.WriteString("; __s.rfind(&__substr).map(|__i| __i as " + rustIntType() + ").unwrap_or(-1) }")
	WriteWrapperSuffix(out)
}

func transpileStringsCount(out *strings.Builder, call *ast.CallExpr) {
	if len(call.Args) < 2 {
		return
	}
	WriteWrapperPrefix(out)
	out.WriteString("{ let __s = ")
	writeOwnedStringStdlibArg(out, call.Args[0])
	out.WriteString("; let __substr = ")
	writeOwnedStringStdlibArg(out, call.Args[1])
	out.WriteString("; if __substr.is_empty() { __s.chars().count() as " + rustIntType() + " + 1 } else { __s.matches(&__substr).count() as " + rustIntType() + " } }")
	WriteWrapperSuffix(out)
}

func transpileStringsCompare(out *strings.Builder, call *ast.CallExpr) {
	if len(call.Args) < 2 {
		return
	}
	WriteWrapperPrefix(out)
	out.WriteString("{ let __a = ")
	writeOwnedStringStdlibArg(out, call.Args[0])
	out.WriteString("; let __b = ")
	writeOwnedStringStdlibArg(out, call.Args[1])
	out.WriteString("; match __a.cmp(&__b) { std::cmp::Ordering::Less => -1, std::cmp::Ordering::Equal => 0, std::cmp::Ordering::Greater => 1 } }")
	WriteWrapperSuffix(out)
}

func transpileStringsCut(out *strings.Builder, call *ast.CallExpr) {
	if len(call.Args) < 2 {
		return
	}
	out.WriteString("{ let __s = ")
	writeOwnedStringStdlibArg(out, call.Args[0])
	out.WriteString("; let __sep = ")
	writeOwnedStringStdlibArg(out, call.Args[1])
	out.WriteString("; if let Some(__idx) = __s.find(&__sep) { let __before = __s[..__idx].to_string(); let __after = __s[__idx + __sep.len()..].to_string(); (")
	WriteWrapperPrefix(out)
	out.WriteString("__before")
	WriteWrapperSuffix(out)
	out.WriteString(", ")
	WriteWrapperPrefix(out)
	out.WriteString("__after")
	WriteWrapperSuffix(out)
	// The Go signature returns `(string, string, bool)` — the bool slot is a
	// predeclared Copy scalar, so emit it bare to match the widened shape.
	out.WriteString(", true) } else { (")
	WriteWrapperPrefix(out)
	out.WriteString("__s")
	WriteWrapperSuffix(out)
	out.WriteString(", ")
	WriteWrapperPrefix(out)
	out.WriteString("String::new()")
	WriteWrapperSuffix(out)
	out.WriteString(", false) } }")
}

func transpileStringsHasSuffix(out *strings.Builder, call *ast.CallExpr) {
	writeStringBinaryResult(out, call, "ends_with")
}

func transpileStringsHasPrefix(out *strings.Builder, call *ast.CallExpr) {
	writeStringBinaryResult(out, call, "starts_with")
}

func transpileStringsTrimSuffix(out *strings.Builder, call *ast.CallExpr) {
	if len(call.Args) < 2 {
		return
	}
	WriteWrapperPrefix(out)
	out.WriteString("{ let __s = ")
	writeOwnedStringStdlibArg(out, call.Args[0])
	out.WriteString("; let __suffix = ")
	writeOwnedStringStdlibArg(out, call.Args[1])
	out.WriteString("; __s.strip_suffix(&__suffix).unwrap_or(&__s).to_string() }")
	WriteWrapperSuffix(out)
}

func transpileStringsTrimPrefix(out *strings.Builder, call *ast.CallExpr) {
	if len(call.Args) < 2 {
		return
	}
	WriteWrapperPrefix(out)
	out.WriteString("{ let __s = ")
	writeOwnedStringStdlibArg(out, call.Args[0])
	out.WriteString("; let __prefix = ")
	writeOwnedStringStdlibArg(out, call.Args[1])
	out.WriteString("; __s.strip_prefix(&__prefix).unwrap_or(&__s).to_string() }")
	WriteWrapperSuffix(out)
}

func transpileStringsIndexAny(out *strings.Builder, call *ast.CallExpr) {
	if len(call.Args) < 2 {
		return
	}
	WriteWrapperPrefix(out)
	out.WriteString("{ let __s = ")
	writeOwnedStringStdlibArg(out, call.Args[0])
	out.WriteString("; let __chars = ")
	writeOwnedStringStdlibArg(out, call.Args[1])
	out.WriteString("; __s.char_indices().find(|(_, __ch)| __chars.contains(*__ch)).map(|(__i, _)| __i as " + rustIntType() + ").unwrap_or(-1) }")
	WriteWrapperSuffix(out)
}

func transpileStringsSplit(out *strings.Builder, call *ast.CallExpr) {
	if len(call.Args) < 2 {
		return
	}
	WriteWrapperPrefix(out)
	out.WriteString("{ let __s = ")
	writeOwnedStringStdlibArg(out, call.Args[0])
	out.WriteString("; let __sep = ")
	writeOwnedStringStdlibArg(out, call.Args[1])
	out.WriteString("; __s.split(&__sep).map(|__part| __part.to_string()).collect::<Vec<String>>() }")
	WriteWrapperSuffix(out)
}

func transpileStringsJoin(out *strings.Builder, call *ast.CallExpr) {
	if len(call.Args) < 2 {
		return
	}
	WriteWrapperPrefix(out)
	out.WriteString("{ let __parts = ")
	writeOwnedStringSliceStdlibArg(out, call.Args[0])
	out.WriteString("; let __sep = ")
	writeOwnedStringStdlibArg(out, call.Args[1])
	out.WriteString("; __parts.join(&__sep) }")
	WriteWrapperSuffix(out)
}

func transpileStringsFields(out *strings.Builder, call *ast.CallExpr) {
	if len(call.Args) == 0 {
		return
	}
	WriteWrapperPrefix(out)
	out.WriteString("{ let __s = ")
	writeOwnedStringStdlibArg(out, call.Args[0])
	out.WriteString("; __s.split_whitespace().map(|__part| __part.to_string()).collect::<Vec<String>>() }")
	WriteWrapperSuffix(out)
}

func transpileStringsReplace(out *strings.Builder, call *ast.CallExpr) {
	if len(call.Args) < 4 {
		return
	}
	WriteWrapperPrefix(out)
	out.WriteString("{ let __s = ")
	writeOwnedStringStdlibArg(out, call.Args[0])
	out.WriteString("; let __old = ")
	writeOwnedStringStdlibArg(out, call.Args[1])
	out.WriteString("; let __new = ")
	writeOwnedStringStdlibArg(out, call.Args[2])
	out.WriteString("; let __n = ")
	TranspileExpression(out, call.Args[3])
	out.WriteString("; if __n < 0 { __s.replace(&__old, &__new) } else { __s.replacen(&__old, &__new, __n as usize) } }")
	WriteWrapperSuffix(out)
}

func transpileStringsReplaceAll(out *strings.Builder, call *ast.CallExpr) {
	if len(call.Args) < 3 {
		return
	}
	WriteWrapperPrefix(out)
	out.WriteString("{ let __s = ")
	writeOwnedStringStdlibArg(out, call.Args[0])
	out.WriteString("; let __old = ")
	writeOwnedStringStdlibArg(out, call.Args[1])
	out.WriteString("; let __new = ")
	writeOwnedStringStdlibArg(out, call.Args[2])
	out.WriteString("; __s.replace(&__old, &__new) }")
	WriteWrapperSuffix(out)
}

func transpileStringsRepeat(out *strings.Builder, call *ast.CallExpr) {
	if len(call.Args) < 2 {
		return
	}
	WriteWrapperPrefix(out)
	out.WriteString("{ let __s = ")
	writeOwnedStringStdlibArg(out, call.Args[0])
	out.WriteString("; let __count = ")
	writeNumericConversionValue(out, call.Args[1])
	out.WriteString("; __s.repeat(__count as usize) }")
	WriteWrapperSuffix(out)
}

func transpileStringsEqualFold(out *strings.Builder, call *ast.CallExpr) {
	if len(call.Args) < 2 {
		return
	}
	WriteWrapperPrefix(out)
	out.WriteString("{ let __a = ")
	writeOwnedStringStdlibArg(out, call.Args[0])
	out.WriteString("; let __b = ")
	writeOwnedStringStdlibArg(out, call.Args[1])
	out.WriteString("; __a.to_lowercase() == __b.to_lowercase() }")
	WriteWrapperSuffix(out)
}

func transpileStringsTrimLeft(out *strings.Builder, call *ast.CallExpr) {
	transpileStringsTrimCutset(out, call, "trim_start_matches")
}

func transpileStringsTrimRight(out *strings.Builder, call *ast.CallExpr) {
	transpileStringsTrimCutset(out, call, "trim_end_matches")
}

func transpileStringsTrim(out *strings.Builder, call *ast.CallExpr) {
	transpileStringsTrimCutset(out, call, "trim_matches")
}

func transpileStringsTrimCutset(out *strings.Builder, call *ast.CallExpr, method string) {
	if len(call.Args) < 2 {
		return
	}
	WriteWrapperPrefix(out)
	out.WriteString("{ let __s = ")
	writeOwnedStringStdlibArg(out, call.Args[0])
	out.WriteString("; let __cutset = ")
	writeOwnedStringStdlibArg(out, call.Args[1])
	out.WriteString("; __s.")
	out.WriteString(method)
	out.WriteString("(|__ch| __cutset.contains(__ch)).to_string() }")
	WriteWrapperSuffix(out)
}

func transpileSortStrings(out *strings.Builder, call *ast.CallExpr) {
	if len(call.Args) > 0 {
		transpileNilSafeSort(out, call.Args[0])
	}
}

func transpileSortInts(out *strings.Builder, call *ast.CallExpr) {
	if len(call.Args) > 0 {
		transpileNilSafeSort(out, call.Args[0])
	}
}

func transpileSlicesSort(out *strings.Builder, call *ast.CallExpr) {
	if len(call.Args) > 0 {
		transpileNilSafeSort(out, call.Args[0])
	}
}

func transpileSortSearch(out *strings.Builder, call *ast.CallExpr) {
	if len(call.Args) < 2 {
		return
	}
	out.WriteString("{ let mut __sort_i: " + rustIntType() + " = 0; let mut __sort_j: " + rustIntType() + " = (")
	TranspileExpression(out, call.Args[0])
	out.WriteString(") as " + rustIntType() + "; let __sort_pred = ")
	if !writeFunctionValueHandle(out, call.Args[1]) {
		TranspileExpression(out, call.Args[1])
	}
	out.WriteString("; while __sort_i < __sort_j { let __sort_h = (((__sort_i as u64 + __sort_j as u64) >> 1) as " + rustIntType() + "); let __sort_ok = { let mut __pred_guard = __sort_pred")
	WriteBorrowMethod(out, true)
	out.WriteString("; let __pred = __pred_guard.as_mut().expect(\"sort.Search predicate is nil\"); __pred(")
	writeSortIndexArg(out, "__sort_h")
	out.WriteString(") }; if !__sort_ok { __sort_i = __sort_h + 1; } else { __sort_j = __sort_h; } } __sort_i }")
}

func transpileSortFind(out *strings.Builder, call *ast.CallExpr) {
	if len(call.Args) < 2 {
		return
	}
	out.WriteString("{ let __sort_n: " + rustIntType() + " = (")
	TranspileExpression(out, call.Args[0])
	out.WriteString(") as " + rustIntType() + "; let mut __sort_i: " + rustIntType() + " = 0; let mut __sort_j: " + rustIntType() + " = __sort_n; let __sort_cmp = ")
	if !writeFunctionValueHandle(out, call.Args[1]) {
		TranspileExpression(out, call.Args[1])
	}
	out.WriteString("; while __sort_i < __sort_j { let __sort_h = (((__sort_i as u64 + __sort_j as u64) >> 1) as " + rustIntType() + "); let __sort_order = { let mut __cmp_guard = __sort_cmp")
	WriteBorrowMethod(out, true)
	out.WriteString("; let __cmp = __cmp_guard.as_mut().expect(\"sort.Find comparator is nil\"); __cmp(")
	writeSortIndexArg(out, "__sort_h")
	out.WriteString(") }; if __sort_order > 0 { __sort_i = __sort_h + 1; } else { __sort_j = __sort_h; } } let __sort_found = __sort_i < __sort_n && { let mut __cmp_guard = __sort_cmp")
	WriteBorrowMethod(out, true)
	out.WriteString("; let __cmp = __cmp_guard.as_mut().expect(\"sort.Find comparator is nil\"); __cmp(")
	writeSortIndexArg(out, "__sort_i")
	out.WriteString(") == 0 }; (__sort_i, __sort_found) }")
}

func transpileSortInterfaceSort(out *strings.Builder, call *ast.CallExpr) {
	if len(call.Args) < 1 {
		return
	}
	arg := call.Args[0]
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.GetType(arg) == nil {
		out.WriteString("/* ERROR: Type information required for sort.Sort */ unimplemented!(\"type info required for sort.Sort\")")
		return
	}
	out.WriteString("{ let mut __sort_data = ")
	if !writeSortInterfaceReceiverValue(out, arg, typeInfo.GetType(arg)) {
		TranspileExpressionContext(out, arg, LValue)
	}
	out.WriteString("; let __sort_len = __sort_data.len(); for __sort_i in 1..(__sort_len as usize) { let mut __sort_j = __sort_i as " + rustIntType() + "; while __sort_j > 0 { if !__sort_data.less(")
	writeSortInterfaceMethodArgs(out, []string{"__sort_j", "__sort_j - 1"})
	out.WriteString(") { break; } __sort_data.swap(")
	writeSortInterfaceMethodArgs(out, []string{"__sort_j", "__sort_j - 1"})
	out.WriteString("); __sort_j -= 1; } } }")
}

func transpileSortSliceStable(out *strings.Builder, call *ast.CallExpr) {
	if writeSourceSortSlice(out, call, true) {
		return
	}
	transpileSortSlice(out, call)
}

// writeSourceSortSlice writes sort.Slice and sort.SliceStable as Go's own,
// translated from source: pdqsort_func and stable_func over a lessSwap of
// the program's less and a swap of the slice's elements, which
// reflectlite.Swapper gives Go's sort.Slice. sort.Slice is not stable, so
// equal elements come out in the order Go's pdqsort leaves them, and a
// large slice sorts in n log n.
func writeSourceSortSlice(out *strings.Builder, call *ast.CallExpr, stable bool) bool {
	if len(call.Args) < 2 {
		return false
	}
	ctx := GetTranspileContext()
	if ctx == nil || ctx.PackageMapping == nil || ctx.PackageMapping["sort"] == "" {
		return false
	}
	if typeInfo := GetTypeInfo(); typeInfo == nil || typeInfo.pkg == nil || typeInfo.pkg.Path() == "sort" {
		return false
	}
	crate := "::" + ctx.PackageMapping["sort"] + "::"
	intCell := goTypesWrappedRustType(rustIntType())
	out.WriteString("{ let __sort_target = ")
	writeSortSliceTarget(out, call.Args[0])
	out.WriteString("; let __sort_less = ")
	if !writeFunctionValueHandle(out, call.Args[1]) {
		TranspileExpression(out, call.Args[1])
	}
	out.WriteString("; let __sort_len = { let __sort_guard = __sort_target")
	WriteBorrowMethod(out, false)
	out.WriteString("; __sort_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }; ")
	out.WriteString("let __sort_swap_target = __sort_target.clone(); let __sort_swap = ")
	WriteWrapperOptionPrefix(out)
	out.WriteString("Some(" + funcValueConstructor() + "move |__sort_i: " + intCell + ", __sort_j: " + intCell + "| { ")
	out.WriteString("let __sort_i = (*__sort_i")
	WriteBorrowMethod(out, false)
	out.WriteString(".as_ref().unwrap()) as usize; let __sort_j = (*__sort_j")
	WriteBorrowMethod(out, false)
	out.WriteString(".as_ref().unwrap()) as usize; let mut __sort_guard = __sort_swap_target")
	WriteBorrowMethod(out, true)
	out.WriteString("; if let Some(__sort_values) = __sort_guard.as_mut() { __sort_values.swap(__sort_i, __sort_j); } }) as " + funcValueRustType(intCell+", "+intCell, "()") + ")")
	WriteWrapperOptionSuffix(out)
	out.WriteString("; let __sort_data = ")
	WriteWrapperOptionPrefix(out)
	out.WriteString("Some(" + crate + "lessSwap { less: __sort_less, swap: __sort_swap })")
	WriteWrapperOptionSuffix(out)
	out.WriteString("; ")
	if stable {
		out.WriteString(crate + "stable_func(__sort_data, ")
		writeSortIndexArg(out, "__sort_len as "+rustIntType())
		out.WriteString("); }")
		return true
	}
	out.WriteString(crate + "pdqsort_func(__sort_data, ")
	writeSortIndexArg(out, "0")
	out.WriteString(", ")
	writeSortIndexArg(out, "__sort_len as "+rustIntType())
	out.WriteString(", ")
	writeSortIndexArg(out, "(usize::BITS - __sort_len.leading_zeros()) as "+rustIntType())
	out.WriteString("); }")
	return true
}

// transpileSortSliceIsSorted writes sort.SliceIsSorted as Go's loop, which
// asks less of each element and the one before it, from the end. Go's
// reads the slice's length through reflectlite; the result is in a cell, as
// the function's translated from source is.
func transpileSortSliceIsSorted(out *strings.Builder, call *ast.CallExpr) {
	if len(call.Args) < 2 {
		return
	}
	WriteWrapperPrefix(out)
	out.WriteString("{ let __sort_target = ")
	writeSortSliceTarget(out, call.Args[0])
	out.WriteString("; let __sort_less = ")
	if !writeFunctionValueHandle(out, call.Args[1]) {
		TranspileExpression(out, call.Args[1])
	}
	out.WriteString("; let __sort_len = { let __sort_guard = __sort_target")
	WriteBorrowMethod(out, false)
	out.WriteString("; __sort_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) } as " + rustIntType() + "; let __less = __sort_less")
	WriteBorrowMethod(out, false)
	out.WriteString(".as_ref().expect(\"sort.SliceIsSorted less function is nil\").clone(); let mut __sorted = true; let mut __sort_i = __sort_len - 1; while __sort_i > 0 { if __less(")
	writeSortIndexArg(out, "__sort_i")
	out.WriteString(", ")
	writeSortIndexArg(out, "__sort_i - 1")
	out.WriteString(") { __sorted = false; break; } __sort_i -= 1; } __sorted }")
	WriteWrapperSuffix(out)
}

func transpileSortSlice(out *strings.Builder, call *ast.CallExpr) {
	if len(call.Args) < 2 {
		return
	}
	if writeSourceSortSlice(out, call, false) {
		return
	}
	out.WriteString("{ let __sort_target = ")
	writeSortSliceTarget(out, call.Args[0])
	out.WriteString("; let __sort_less = ")
	if !writeFunctionValueHandle(out, call.Args[1]) {
		TranspileExpression(out, call.Args[1])
	}
	out.WriteString("; let __sort_len = { let __sort_guard = __sort_target")
	WriteBorrowMethod(out, false)
	out.WriteString("; __sort_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }; ")
	out.WriteString("for __sort_i in 1..__sort_len { let mut __sort_j = __sort_i; while __sort_j > 0 { let __should_swap = { let mut __less_guard = __sort_less")
	WriteBorrowMethod(out, true)
	out.WriteString("; let __less = __less_guard.as_mut().expect(\"sort.Slice less function is nil\"); __less(")
	writeSortIndexArg(out, "__sort_j as "+rustIntType())
	out.WriteString(", ")
	writeSortIndexArg(out, "(__sort_j - 1) as "+rustIntType())
	out.WriteString(") }; if !__should_swap { break; } { let mut __sort_guard = __sort_target")
	WriteBorrowMethod(out, true)
	out.WriteString("; if let Some(__sort_values) = __sort_guard.as_mut() { __sort_values.swap(__sort_j, __sort_j - 1); } } __sort_j -= 1; } } }")
}

func writeSortInterfaceReceiverValue(out *strings.Builder, arg ast.Expr, typ types.Type) bool {
	named, ok := sortInterfaceNamedReceiverType(typ)
	if !ok {
		return false
	}
	rustType := goTypesTypeToRust(named)
	if sortInterfaceArgEmitsBareNamedValue(arg, named) {
		TranspileExpression(out, arg)
		return true
	}
	if sortInterfaceArgExposesNamedInnerHandle(arg, named) {
		out.WriteString(rustType)
		out.WriteString("(")
		TranspileExpressionContext(out, arg, LValue)
		out.WriteString(".clone())")
		return true
	}
	out.WriteString("(*")
	TranspileExpressionContext(out, arg, LValue)
	WriteBorrowMethod(out, false)
	out.WriteString(".as_ref().unwrap()).clone()")
	return true
}

func sortInterfaceNamedReceiverType(typ types.Type) (*types.Named, bool) {
	if typ == nil {
		return nil, false
	}
	unaliased := types.Unalias(typ)
	if ptr, ok := unaliased.(*types.Pointer); ok {
		if named, ok := types.Unalias(ptr.Elem()).(*types.Named); ok {
			return named, true
		}
		return nil, false
	}
	if named, ok := unaliased.(*types.Named); ok {
		return named, true
	}
	return nil, false
}

func sortInterfaceArgEmitsBareNamedValue(arg ast.Expr, named *types.Named) bool {
	expr := unwrapParens(arg)
	if named == nil {
		return false
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		return false
	}
	typ := typeInfo.GetType(expr)
	if typ == nil || !types.Identical(types.Unalias(typ), types.Unalias(named)) {
		return false
	}
	if call, ok := expr.(*ast.CallExpr); ok && typeInfo.IsTypeConversion(call) && !typeConversionEmitsWrappedValue(call) {
		return true
	}
	if _, ok := expr.(*ast.CompositeLit); !ok {
		return false
	}
	switch types.Unalias(typ).Underlying().(type) {
	case *types.Struct, *types.Array, *types.Slice:
		return true
	default:
		return false
	}
}

func sortInterfaceArgExposesNamedInnerHandle(arg ast.Expr, named *types.Named) bool {
	ident, ok := unwrapParens(arg).(*ast.Ident)
	if !ok || !isCurrentReceiverIdent(ident) || named == nil || named.Obj() == nil {
		return false
	}
	if currentReceiverType != named.Obj().Name() {
		return false
	}
	_, isTypeDef := LookupTypeDefinition(currentReceiverType)
	return isTypeDef
}

func writeSortInterfaceMethodArgs(out *strings.Builder, args []string) {
	for i, arg := range args {
		if i > 0 {
			out.WriteString(", ")
		}
		writeSortIndexArg(out, arg)
	}
}

// writeSortSliceTarget writes the cell sort.Slice, sort.SliceStable and
// sort.SliceIsSorted sort through. A value of a defined slice type, "type
// People []Person", is its newtype, which holds the slice's handle (#583).
// A range variable over a [][]T holds the element's header bare; the sort
// goes through a cell of its own holding a copy of the header, which
// shares the element's backing, so the swaps reach groups[i] as Go's do.
func writeSortSliceTarget(out *strings.Builder, expr ast.Expr) {
	if writeNamedSliceInnerHandleClone(out, expr) {
		return
	}
	if ident, ok := bareSliceRangeValue(expr); ok {
		WriteWrapperPrefix(out)
		out.WriteString(rustIdentForUseWithCapture(ident))
		out.WriteString(".clone()")
		WriteWrapperSuffix(out)
		return
	}
	TranspileExpressionContext(out, expr, LValue)
	out.WriteString(".clone()")
}

func writeSortIndexArg(out *strings.Builder, value string) {
	WriteWrapperPrefix(out)
	out.WriteString(value)
	WriteWrapperSuffix(out)
}

func transpileNilSafeSort(out *strings.Builder, arg ast.Expr) {
	out.WriteString("{ let __sort_target = ")
	TranspileExpressionContext(out, arg, LValue)
	out.WriteString(".clone(); let mut __sort_guard = __sort_target")
	WriteBorrowMethod(out, true)
	out.WriteString("; if let Some(__sort_values) = __sort_guard.as_mut() { __sort_values.sort(); } }")
}

func writeSortFuncWrappedElement(out *strings.Builder, name string, elemIsInterface, elemHasInherentWrapper, elemIsBareStruct bool) {
	if elemIsBareStruct {
		// A function-local struct type's comparison takes the struct
		// itself, so the element goes as a copy of its value: a struct's
		// Clone shares its fields' cells with the element (#594).
		out.WriteString(name)
		out.WriteString(".__go_value_clone()")
		return
	}
	if elemIsInterface {
		if elemHasInherentWrapper {
			// Local named interface slices wrap each element as
			// Rc<RefCell<Option<Box<dyn Trait>>>>; the closure now takes the
			// wrapped handle directly, so clone it through the iter ref.
			out.WriteString(name)
			out.WriteString(".clone()")
			return
		}
		out.WriteString(name)
		out.WriteString(".as_ref()")
		return
	}
	if elemHasInherentWrapper {
		// Element is already in wrapper shape (pointer/slice/map/chan/fn);
		// cloning the iter ref yields the closure's parameter type directly.
		out.WriteString(name)
		out.WriteString(".clone()")
		return
	}
	WriteWrapperPrefix(out)
	out.WriteString(name)
	out.WriteString(".clone()")
	WriteWrapperSuffix(out)
}

func writeSortFuncComparatorCall(out *strings.Builder, cmp ast.Expr, elemIsInterface, elemHasInherentWrapper, elemIsBareStruct bool) {
	if writeDirectFunctionReference(out, cmp) {
		out.WriteString("(")
		writeSortFuncWrappedElement(out, "__a", elemIsInterface, elemHasInherentWrapper, elemIsBareStruct)
		out.WriteString(", ")
		writeSortFuncWrappedElement(out, "__b", elemIsInterface, elemHasInherentWrapper, elemIsBareStruct)
		out.WriteString(")")
		return
	}

	out.WriteString("{ let mut __cmp_guard = __cmp_holder")
	WriteBorrowMethod(out, true)
	out.WriteString("; let __cmp_fn = __cmp_guard.as_mut().unwrap(); (*__cmp_fn)(")
	writeSortFuncWrappedElement(out, "__a", elemIsInterface, elemHasInherentWrapper, elemIsBareStruct)
	out.WriteString(", ")
	writeSortFuncWrappedElement(out, "__b", elemIsInterface, elemHasInherentWrapper, elemIsBareStruct)
	out.WriteString(") }")
}

// sortComparatorTakesBareStruct reports whether a sort's comparison takes
// a function-local struct itself rather than its wrapped value. The
// comparison's declared parameter decides: a generic function's T takes a
// wrapped value whatever the call instantiates it with, so a function's own
// signature is read, not its instance's.
func sortComparatorTakesBareStruct(typeInfo *TypeInfo, cmp ast.Expr) bool {
	var sig *types.Signature
	fnExpr := unwrapParens(cmp)
	switch e := fnExpr.(type) {
	case *ast.IndexExpr:
		fnExpr = unwrapParens(e.X)
	case *ast.IndexListExpr:
		fnExpr = unwrapParens(e.X)
	}
	var name *ast.Ident
	switch e := fnExpr.(type) {
	case *ast.Ident:
		name = e
	case *ast.SelectorExpr:
		name = e.Sel
	}
	if name != nil {
		if fn, ok := typeInfo.GetObject(name).(*types.Func); ok {
			sig, _ = fn.Origin().Type().(*types.Signature)
		}
	}
	if sig == nil {
		if typ := typeInfo.GetType(cmp); typ != nil {
			sig, _ = typ.Underlying().(*types.Signature)
		}
	}
	if sig == nil || sig.Params().Len() == 0 {
		return false
	}
	return typeIsRegisteredBareStructAlias(sig.Params().At(0).Type())
}

func writeDirectFunctionReference(out *strings.Builder, expr ast.Expr) bool {
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		return false
	}

	switch e := expr.(type) {
	case *ast.Ident:
		if _, ok := typeInfo.GetObject(e).(*types.Func); !ok {
			return false
		}
		out.WriteString(rustFunctionNameForUse(e.Name))
		return true
	case *ast.SelectorExpr:
		if _, ok := typeInfo.GetObject(e.Sel).(*types.Func); !ok {
			return false
		}
		TranspileExpression(out, e)
		return true
	default:
		return false
	}
}

func transpileSlicesSortFunc(out *strings.Builder, call *ast.CallExpr) {
	if len(call.Args) < 2 {
		return
	}

	elemIsInterface := false
	elemHasInherentWrapper := false
	elemIsBareStruct := false
	if typeInfo := GetTypeInfo(); typeInfo != nil {
		if _, ok := localInterfaceSliceElemName(typeInfo.GetType(call.Args[0])); ok {
			elemIsInterface = true
		}
		if elemType := typeInfo.GetSliceElemType(call.Args[0]); elemType != nil {
			elemHasInherentWrapper = TypeHasInherentWrapper(elemType)
		}
		elemIsBareStruct = sortComparatorTakesBareStruct(typeInfo, call.Args[1])
	}

	usesFunctionValue := false
	var direct strings.Builder
	if !writeDirectFunctionReference(&direct, call.Args[1]) {
		usesFunctionValue = true
	}

	out.WriteString("{ ")
	if usesFunctionValue {
		out.WriteString("let __cmp_holder = ")
		TranspileExpression(out, call.Args[1])
		out.WriteString("; ")
	}
	out.WriteString("let mut __sort_guard = ")
	TranspileExpressionContext(out, call.Args[0], LValue)
	WriteBorrowMethod(out, true)
	out.WriteString("; if let Some(__sort_values) = __sort_guard.as_mut() { __sort_values.sort_by(|__a, __b| { let __cmp = ")
	if usesFunctionValue {
		writeSortFuncComparatorCall(out, call.Args[1], elemIsInterface, elemHasInherentWrapper, elemIsBareStruct)
	} else {
		out.WriteString(direct.String())
		out.WriteString("(")
		writeSortFuncWrappedElement(out, "__a", elemIsInterface, elemHasInherentWrapper, elemIsBareStruct)
		out.WriteString(", ")
		writeSortFuncWrappedElement(out, "__b", elemIsInterface, elemHasInherentWrapper, elemIsBareStruct)
		out.WriteString(")")
	}
	// Comparator returns a bare Go int (i32) under the widened scalar return
	// rule, so the result is already a primitive and `.cmp(&0)` applies to it
	// directly without a wrap/unwrap dance.
	out.WriteString("; let __ord = __cmp.cmp(&0); __ord }); } }")
}

func transpileSlicesContains(out *strings.Builder, call *ast.CallExpr) {
	if len(call.Args) < 2 {
		return
	}
	if typeInfo := GetTypeInfo(); typeInfo != nil {
		if writeSlicesContainsPointerIdentity(out, call, typeInfo) {
			return
		}
		if elemName, ok := localInterfaceSliceElemName(typeInfo.GetType(call.Args[0])); ok {
			elemSnake := traitMethodSuffix(elemName)
			WriteWrapperPrefix(out)
			out.WriteString("{ let __slice_holder = ")
			TranspileExpressionContext(out, call.Args[0], LValue)
			out.WriteString(".clone(); let __slice_guard = __slice_holder")
			WriteBorrowMethod(out, false)
			out.WriteString("; let __slice = __slice_guard.as_ref().unwrap(); ")
			if ident, ok := call.Args[1].(*ast.Ident); ok && ident.Name == "nil" {
				out.WriteString("__slice.iter().any(|__item| { let __item_guard = __item")
				WriteBorrowMethod(out, false)
				out.WriteString("; __item_guard.as_ref().is_none() }) }")
			} else if isBareLocalInterfaceValue(call.Args[1]) {
				out.WriteString("let __value = ")
				TranspileExpression(out, call.Args[1])
				out.WriteString("; __slice.iter().any(|__item| { let __item_guard = __item")
				WriteBorrowMethod(out, false)
				out.WriteString("; if let Some(__left) = __item_guard.as_ref() { __left.as_ref().__go_eq_")
				out.WriteString(elemSnake)
				out.WriteString("(__value) } else { false } }) }")
			} else {
				out.WriteString("let __value_holder = ")
				TranspileExpressionContext(out, call.Args[1], LValue)
				out.WriteString(".clone(); let __value_guard = __value_holder")
				WriteBorrowMethod(out, false)
				out.WriteString("; let __value_option = __value_guard.as_ref().map(|__value| __value.clone()); std::mem::drop(__value_guard); __slice.iter().any(|__item| { let __item_guard = __item")
				WriteBorrowMethod(out, false)
				out.WriteString("; match (__item_guard.as_ref(), __value_option.as_ref()) { (Some(__left), Some(__right)) => __left.as_ref().__go_eq_")
				out.WriteString(elemSnake)
				out.WriteString("(__right.as_ref()), (None, None) => true, _ => false } }) }")
			}
			WriteWrapperSuffix(out)
			return
		}
	}
	WriteWrapperPrefix(out)
	out.WriteString("{ let __slice_holder = ")
	TranspileExpressionContext(out, call.Args[0], LValue)
	out.WriteString(".clone(); let __slice_guard = __slice_holder")
	WriteBorrowMethod(out, false)
	out.WriteString("; let __slice = __slice_guard.as_ref().unwrap(); let __value = ")
	writeMaybeUnwrappedExpression(out, call.Args[1])
	out.WriteString("; __slice.contains(&__value) }")
	WriteWrapperSuffix(out)
}

func writeSlicesContainsPointerIdentity(out *strings.Builder, call *ast.CallExpr, typeInfo *TypeInfo) bool {
	if len(call.Args) < 2 || typeInfo == nil {
		return false
	}
	sliceType := typeInfo.GetType(call.Args[0])
	valueType := typeInfo.GetType(call.Args[1])
	if sliceType == nil || valueType == nil {
		return false
	}
	slice, ok := types.Unalias(sliceType).Underlying().(*types.Slice)
	if !ok {
		return false
	}
	if _, ok := types.Unalias(slice.Elem()).(*types.Pointer); !ok {
		return false
	}
	if _, ok := types.Unalias(valueType).(*types.Pointer); !ok || !types.AssignableTo(valueType, slice.Elem()) {
		return false
	}
	WriteWrapperPrefix(out)
	out.WriteString("{ let __slice_holder = ")
	TranspileExpressionContext(out, call.Args[0], LValue)
	out.WriteString(".clone(); let __slice_guard = __slice_holder")
	WriteBorrowMethod(out, false)
	out.WriteString("; let __slice = __slice_guard.as_ref().unwrap(); let __value = ")
	writePointerHandleExpression(out, call.Args[1])
	out.WriteString("; __slice.iter().any(|__item| { let __both_nil = (*__item")
	WriteBorrowMethod(out, false)
	out.WriteString(").is_none() && (*__value")
	WriteBorrowMethod(out, false)
	out.WriteString(").is_none(); __both_nil || ")
	out.WriteString(GetOuterWrapperType())
	out.WriteString("::ptr_eq(__item, &__value) }) }")
	WriteWrapperSuffix(out)
	return true
}

func writeSliceCopyKeepingNil(out *strings.Builder, arg ast.Expr) {
	if _, _, named := namedSliceTypeForExpr(arg); named || sliceConversionSourceIsBare(arg) {
		WriteWrapperPrefix(out)
		writeUnwrappedSliceClone(out, arg)
		WriteWrapperSuffix(out)
		return
	}
	trackWrapperImports()
	out.WriteString("{ let __source = ")
	writeSliceCellHandle(out, arg)
	out.WriteString("; let __elements = __source")
	WriteBorrowMethod(out, false)
	out.WriteString(".as_ref().map(|__v| __v.iter().cloned().collect::<Vec<_>>()); ")
	out.WriteString(GetOuterWrapperType() + "::new(" + GetInnerWrapperType() + "::new(__elements)) }")
}

func transpileSlicesClone(out *strings.Builder, call *ast.CallExpr) {
	if len(call.Args) != 1 {
		out.WriteString("/* ERROR: slices.Clone expects 1 argument */")
		return
	}
	writeSliceCopyKeepingNil(out, call.Args[0])
}

func transpileSlicesClip(out *strings.Builder, call *ast.CallExpr) {
	if len(call.Args) != 1 {
		out.WriteString("/* ERROR: slices.Clip expects 1 argument */")
		return
	}
	writeSliceCopyKeepingNil(out, call.Args[0])
}

func transpileSlicesDelete(out *strings.Builder, call *ast.CallExpr) {
	if len(call.Args) != 3 {
		out.WriteString("/* ERROR: slices.Delete expects 3 arguments */")
		return
	}
	out.WriteString("{ let __slice_holder = ")
	TranspileExpressionContext(out, call.Args[0], LValue)
	out.WriteString(".clone(); let mut __slice_guard = __slice_holder")
	WriteBorrowMethod(out, true)
	out.WriteString("; let __slice = __slice_guard.get_or_insert_with(Vec::new); let __i = ")
	writeExpressionAsUsize(out, call.Args[1])
	out.WriteString("; let __j = ")
	writeExpressionAsUsize(out, call.Args[2])
	out.WriteString("; if __i <= __j && __j <= __slice.len() { __slice.drain(__i..__j); } __slice_holder.clone() }")
}

func transpileStrconvItoa(out *strings.Builder, call *ast.CallExpr) {
	if len(call.Args) > 0 {
		WriteWrapperPrefix(out)
		out.WriteString("(")
		writeNumericConversionValue(out, call.Args[0])
		out.WriteString(").to_string()")
		WriteWrapperSuffix(out)
	}
}

func transpileStrconvAtoi(out *strings.Builder, call *ast.CallExpr) {
	if len(call.Args) > 0 {
		// strconv.Atoi returns (int, error). The int slot is a predeclared
		// Copy scalar, so it lowers to a bare i32 at the boundary; the error
		// slot keeps the wrapped representation.
		out.WriteString("{ let __atoi_input = ")
		writeStringSequenceOwnedValue(out, call.Args[0])
		out.WriteString("; match __atoi_input.parse::<" + rustIntType() + ">() { ")
		out.WriteString("Ok(n) => (n, ")
		WriteWrappedNone(out)
		out.WriteString("), ")
		TrackImport("Error")
		out.WriteString("Err(_) => (0 as " + rustIntType() + ", ")
		WriteWrapperPrefix(out)
		out.WriteString(rustErrorFromText("format!(\"strconv.Atoi: parsing \\\"{}\\\": invalid syntax\", __atoi_input)") + ")))) } }")
	}
}

func transpileStrconvParseBool(out *strings.Builder, call *ast.CallExpr) {
	if len(call.Args) > 0 {
		out.WriteString("{ let __parse_bool_input = ")
		writeStringSequenceOwnedValue(out, call.Args[0])
		out.WriteString("; match __parse_bool_input.as_str() { ")
		out.WriteString("\"1\" | \"t\" | \"T\" | \"TRUE\" | \"true\" | \"True\" => (true, ")
		WriteWrappedNone(out)
		out.WriteString("), ")
		out.WriteString("\"0\" | \"f\" | \"F\" | \"FALSE\" | \"false\" | \"False\" => (false, ")
		WriteWrappedNone(out)
		out.WriteString("), ")
		TrackImport("Error")
		out.WriteString("_ => (false, ")
		WriteWrapperPrefix(out)
		out.WriteString(rustErrorFromText("format!(\"strconv.ParseBool: parsing \\\"{}\\\": invalid syntax\", __parse_bool_input)") + ")))) } }")
	}
}

func transpileStrconvFormatFloat(out *strings.Builder, call *ast.CallExpr) {
	NeedStrconvFormat()
	WriteWrapperPrefix(out)
	out.WriteString("go_strconv_format_float(")
	if len(call.Args) > 0 {
		writeUnwrappedForFormat(out, call.Args[0])
	} else {
		out.WriteString("0.0")
	}
	out.WriteString(" as f64, ")
	if len(call.Args) > 1 {
		out.WriteString("char::from_u32((")
		writeUnwrappedForFormat(out, call.Args[1])
		out.WriteString(") as u32).unwrap_or('f')")
	} else {
		out.WriteString("'f'")
	}
	out.WriteString(", ")
	if len(call.Args) > 2 {
		writeUnwrappedForFormat(out, call.Args[2])
	} else {
		out.WriteString("-1")
	}
	out.WriteString(" as i32)")
	WriteWrapperSuffix(out)
}

func transpileStrconvFormatInt(out *strings.Builder, call *ast.CallExpr) {
	NeedStrconvFormat()
	WriteWrapperPrefix(out)
	out.WriteString("go_strconv_format_int(")
	if len(call.Args) > 0 {
		writeUnwrappedForFormat(out, call.Args[0])
	} else {
		out.WriteString("0")
	}
	out.WriteString(" as i64, ")
	if len(call.Args) > 1 {
		writeUnwrappedForFormat(out, call.Args[1])
	} else {
		out.WriteString("10")
	}
	out.WriteString(" as i32)")
	WriteWrapperSuffix(out)
}

func transpileStrconvQuote(out *strings.Builder, call *ast.CallExpr) {
	if len(call.Args) < 1 {
		out.WriteString("/* ERROR: strconv.Quote requires string */ unimplemented!()")
		return
	}

	WriteWrapperPrefix(out)
	out.WriteString("format!(\"{:?}\", ")
	writeOwnedStringStdlibArg(out, call.Args[0])
	out.WriteString(")")
	WriteWrapperSuffix(out)
}

func writeBorrowedWrappedStdlibArg(out *strings.Builder, arg ast.Expr) {
	if lit, ok := arg.(*ast.BasicLit); ok && lit.Kind == token.STRING {
		out.WriteString("&")
		TranspileExpression(out, arg)
		return
	}

	out.WriteString("&*")
	if ident, ok := arg.(*ast.Ident); ok {
		out.WriteString(RustIdentForUse(ident))
	} else {
		out.WriteString("(")
		TranspileExpression(out, arg)
		out.WriteString(")")
	}
	WriteBorrowMethod(out, false)
	out.WriteString(".as_ref().unwrap()")
}

func transpileBase64EncodeToString(out *strings.Builder, call *ast.CallExpr) {
	NeedBase64()
	if len(call.Args) == 0 {
		WriteWrapperPrefix(out)
		out.WriteString("String::new()")
		WriteWrapperSuffix(out)
		return
	}

	WriteWrapperPrefix(out)
	out.WriteString("go_base64_encode(")
	writeBorrowedWrappedStdlibArg(out, call.Args[0])
	out.WriteString(")")
	WriteWrapperSuffix(out)
}

func transpileBase64DecodeString(out *strings.Builder, call *ast.CallExpr) {
	NeedBase64()
	TrackImport("Error")
	out.WriteString("{ match go_base64_decode(")
	if len(call.Args) > 0 {
		writeBorrowedWrappedStdlibArg(out, call.Args[0])
	} else {
		out.WriteString("&String::new()")
	}
	out.WriteString(") { Ok(v) => (")
	WriteWrapperPrefix(out)
	out.WriteString("v")
	WriteWrapperSuffix(out)
	out.WriteString(", ")
	WriteWrappedNone(out)
	out.WriteString("), Err(e) => (")
	WriteWrapperPrefix(out)
	out.WriteString("Vec::<u8>::new()")
	WriteWrapperSuffix(out)
	out.WriteString(", ")
	WriteWrapperPrefix(out)
	out.WriteString(rustErrorFromText("e"))
	WriteWrapperSuffix(out)
	out.WriteString(") } }")
}

type jsonMarshalField struct {
	jsonName  string
	rustName  string
	typ       types.Type
	kind      jsonMarshalFieldKind
	basicKind types.BasicKind
	basicName string
	omitEmpty bool
	named     bool
}

type jsonMarshalFieldKind int

const (
	jsonMarshalBasicField jsonMarshalFieldKind = iota
	jsonMarshalStringMapField
	jsonMarshalStringSliceField
	jsonMarshalByteSliceMapField
)

func jsonFieldName(goName, tag string) (string, bool, bool) {
	jsonTag := reflect.StructTag(tag).Get("json")
	if jsonTag == "-" {
		return "", false, false
	}
	omitEmpty := false
	if idx := strings.Index(jsonTag, ","); idx >= 0 {
		options := strings.Split(jsonTag[idx+1:], ",")
		jsonTag = jsonTag[:idx]
		for _, option := range options {
			if option == "omitempty" {
				omitEmpty = true
			}
		}
	}
	if jsonTag == "" {
		return goName, true, omitEmpty
	}
	return jsonTag, true, omitEmpty
}

func jsonMarshalBasicKindName(kind types.BasicKind) string {
	switch kind {
	case types.Bool:
		return "bool"
	case types.Int:
		return "int"
	case types.Int8:
		return "int8"
	case types.Int16:
		return "int16"
	case types.Int32:
		return "int32"
	case types.Int64:
		return "int64"
	case types.Uint:
		return "uint"
	case types.Uint8:
		return "uint8"
	case types.Uint16:
		return "uint16"
	case types.Uint32:
		return "uint32"
	case types.Uint64:
		return "uint64"
	case types.Uintptr:
		return "uintptr"
	case types.Float32:
		return "float32"
	case types.Float64:
		return "float64"
	case types.String:
		return "string"
	default:
		return ""
	}
}

func isJsonStringMapType(typ types.Type) bool {
	m, ok := types.Unalias(typ).Underlying().(*types.Map)
	if !ok {
		return false
	}
	key, ok := types.Unalias(m.Key()).Underlying().(*types.Basic)
	if !ok || key.Kind() != types.String {
		return false
	}
	elem, ok := types.Unalias(m.Elem()).Underlying().(*types.Basic)
	return ok && elem.Kind() == types.String
}

func isJsonStringSliceType(typ types.Type) bool {
	slice, ok := types.Unalias(typ).Underlying().(*types.Slice)
	if !ok {
		return false
	}
	elem, ok := types.Unalias(slice.Elem()).Underlying().(*types.Basic)
	return ok && elem.Kind() == types.String
}

func isJsonByteSliceType(typ types.Type) bool {
	slice, ok := types.Unalias(typ).Underlying().(*types.Slice)
	if !ok {
		return false
	}
	elem, ok := types.Unalias(slice.Elem()).Underlying().(*types.Basic)
	return ok && elem.Kind() == types.Uint8
}

func isJsonStringByteSliceMapType(typ types.Type) bool {
	m, ok := types.Unalias(typ).Underlying().(*types.Map)
	if !ok {
		return false
	}
	key, ok := types.Unalias(m.Key()).Underlying().(*types.Basic)
	return ok && key.Kind() == types.String && isJsonByteSliceType(m.Elem())
}

func jsonMarshalStructFields(st *types.Struct) ([]jsonMarshalField, bool) {
	fields := []jsonMarshalField{}
	for i := 0; i < st.NumFields(); i++ {
		field := st.Field(i)
		if !field.Exported() {
			continue
		}
		jsonName, include, omitEmpty := jsonFieldName(field.Name(), st.Tag(i))
		if !include {
			continue
		}
		_, named := types.Unalias(field.Type()).(*types.Named)
		basic, ok := types.Unalias(field.Type()).Underlying().(*types.Basic)
		if ok {
			switch basic.Kind() {
			case types.Bool,
				types.Int, types.Int8, types.Int16, types.Int32, types.Int64,
				types.Uint, types.Uint8, types.Uint16, types.Uint32, types.Uint64, types.Uintptr,
				types.Float32, types.Float64,
				types.String:
				fields = append(fields, jsonMarshalField{
					jsonName:  jsonName,
					rustName:  ToSnakeCase(field.Name()),
					typ:       field.Type(),
					kind:      jsonMarshalBasicField,
					basicKind: basic.Kind(),
					basicName: jsonMarshalBasicKindName(basic.Kind()),
					omitEmpty: omitEmpty,
					named:     named,
				})
				continue
			default:
				return nil, false
			}
		}
		if isJsonStringMapType(field.Type()) {
			fields = append(fields, jsonMarshalField{
				jsonName:  jsonName,
				rustName:  ToSnakeCase(field.Name()),
				typ:       field.Type(),
				kind:      jsonMarshalStringMapField,
				omitEmpty: omitEmpty,
			})
			continue
		}
		if isJsonStringSliceType(field.Type()) {
			fields = append(fields, jsonMarshalField{
				jsonName:  jsonName,
				rustName:  ToSnakeCase(field.Name()),
				typ:       field.Type(),
				kind:      jsonMarshalStringSliceField,
				omitEmpty: omitEmpty,
			})
			continue
		}
		if isJsonStringByteSliceMapType(field.Type()) {
			fields = append(fields, jsonMarshalField{
				jsonName:  jsonName,
				rustName:  ToSnakeCase(field.Name()),
				typ:       field.Type(),
				kind:      jsonMarshalByteSliceMapField,
				omitEmpty: omitEmpty,
			})
			continue
		}
		return nil, false
	}
	return fields, true
}

func jsonStructTagFromField(field *ast.Field) string {
	if field == nil || field.Tag == nil {
		return ""
	}
	tag, err := strconv.Unquote(field.Tag.Value)
	if err != nil {
		return ""
	}
	return tag
}

func escapeRustFormatLiteral(s string) string {
	s = strings.ReplaceAll(s, "{", "{{")
	return strings.ReplaceAll(s, "}", "}}")
}

func writeJsonMarshalValueBinding(out *strings.Builder, arg ast.Expr) {
	if _, ok := arg.(*ast.CompositeLit); ok {
		TranspileExpression(out, arg)
		return
	}
	if isExpressionResultBare(arg) {
		TranspileExpression(out, arg)
		return
	}
	out.WriteString("(*")
	TranspileExpressionContext(out, arg, LValue)
	WriteBorrowMethod(out, false)
	out.WriteString(".as_ref().unwrap()).clone()")
}

func writeJsonFieldBorrow(out *strings.Builder, field jsonMarshalField) {
	out.WriteString("__json_value.")
	out.WriteString(field.rustName)
	WriteBorrowMethod(out, false)
	out.WriteString(".as_ref()")
}

func writeJsonFieldValueRef(out *strings.Builder, field jsonMarshalField) {
	writeJsonFieldBorrow(out, field)
	out.WriteString(".unwrap()")
	if field.named {
		out.WriteString(".0")
		WriteBorrowMethod(out, false)
		out.WriteString(".as_ref().unwrap()")
	}
}

func writeJsonNamedClosureValueRef(out *strings.Builder) {
	out.WriteString("__v.0")
	WriteBorrowMethod(out, false)
	out.WriteString(".as_ref().unwrap()")
}

func writeJsonBasicEmptyCondition(out *strings.Builder, field jsonMarshalField) {
	out.WriteString("!(")
	writeJsonFieldBorrow(out, field)
	out.WriteString(".map(|__v| ")
	switch field.basicName {
	case "string":
		if field.named {
			writeJsonNamedClosureValueRef(out)
			out.WriteString(".is_empty()")
		} else {
			out.WriteString("__v.is_empty()")
		}
	case "bool":
		out.WriteString("!*")
		if field.named {
			writeJsonNamedClosureValueRef(out)
		} else {
			out.WriteString("__v")
		}
	case "float32", "float64":
		out.WriteString("*")
		if field.named {
			writeJsonNamedClosureValueRef(out)
		} else {
			out.WriteString("__v")
		}
		out.WriteString(" == 0.0")
	default:
		out.WriteString("*")
		if field.named {
			writeJsonNamedClosureValueRef(out)
		} else {
			out.WriteString("__v")
		}
		out.WriteString(" == 0")
	}
	out.WriteString(").unwrap_or(true))")
}

func writeJsonBasicFieldPush(out *strings.Builder, field jsonMarshalField) {
	if field.omitEmpty {
		out.WriteString("if ")
		writeJsonBasicEmptyCondition(out, field)
		out.WriteString(" { ")
	}
	out.WriteString("__json_fields.push(format!(")
	if field.basicName == "string" {
		out.WriteString(strconv.Quote(strconv.Quote(field.jsonName) + ":\"{}\""))
		out.WriteString(", go_json_escape(")
		writeJsonFieldValueRef(out, field)
		out.WriteString(")")
	} else {
		out.WriteString(strconv.Quote(strconv.Quote(field.jsonName) + ":{}"))
		out.WriteString(", *")
		writeJsonFieldValueRef(out, field)
	}
	out.WriteString("));")
	if field.omitEmpty {
		out.WriteString(" }")
	}
}

func writeJsonStringMapFieldPush(out *strings.Builder, field jsonMarshalField) {
	out.WriteString("{ let __map_guard = __json_value.")
	out.WriteString(field.rustName)
	WriteBorrowMethod(out, false)
	out.WriteString("; ")
	if field.omitEmpty {
		out.WriteString("if let Some(__map) = __map_guard.as_ref() { if !__map.is_empty() { ")
	} else {
		out.WriteString("if let Some(__map) = __map_guard.as_ref() { ")
	}
	out.WriteString("let __map_entries = __map.iter().map(|(__k, __v)| { let __v_guard = __v")
	WriteBorrowMethod(out, false)
	out.WriteString("; format!(\"\\\"{}\\\":\\\"{}\\\"\", go_json_escape(__k), go_json_escape(__v_guard.as_ref().unwrap())) }).collect::<Vec<_>>().join(\",\"); ")
	out.WriteString("__json_fields.push(format!(")
	out.WriteString(strconv.Quote(strconv.Quote(field.jsonName) + ":{{{}}}"))
	out.WriteString(", __map_entries));")
	if field.omitEmpty {
		out.WriteString(" } }")
	} else {
		out.WriteString(" } else { __json_fields.push(")
		out.WriteString(strconv.Quote(strconv.Quote(field.jsonName) + ":null"))
		out.WriteString(".to_string()); }")
	}
	out.WriteString(" }")
}

func writeJsonStringSliceFieldPush(out *strings.Builder, field jsonMarshalField) {
	out.WriteString("{ let __slice_guard = __json_value.")
	out.WriteString(field.rustName)
	WriteBorrowMethod(out, false)
	out.WriteString("; ")
	if field.omitEmpty {
		out.WriteString("if let Some(__slice) = __slice_guard.as_ref() { if !__slice.is_empty() { ")
	} else {
		out.WriteString("if let Some(__slice) = __slice_guard.as_ref() { ")
	}
	out.WriteString("let __slice_entries = __slice.iter().map(|__v| format!(\"\\\"{}\\\"\", go_json_escape(__v))).collect::<Vec<_>>().join(\",\"); ")
	out.WriteString("__json_fields.push(format!(")
	out.WriteString(strconv.Quote(strconv.Quote(field.jsonName) + ":[{}]"))
	out.WriteString(", __slice_entries));")
	if field.omitEmpty {
		out.WriteString(" } }")
	} else {
		out.WriteString(" } else { __json_fields.push(")
		out.WriteString(strconv.Quote(strconv.Quote(field.jsonName) + ":null"))
		out.WriteString(".to_string()); }")
	}
	out.WriteString(" }")
}

func writeJsonByteSliceMapFieldPush(out *strings.Builder, field jsonMarshalField) {
	out.WriteString("{ let __map_guard = __json_value.")
	out.WriteString(field.rustName)
	WriteBorrowMethod(out, false)
	out.WriteString("; ")
	if field.omitEmpty {
		out.WriteString("if let Some(__map) = __map_guard.as_ref() { if !__map.is_empty() { ")
	} else {
		out.WriteString("if let Some(__map) = __map_guard.as_ref() { ")
	}
	out.WriteString("let __map_entries = __map.iter().map(|(__k, __v)| { let __v_guard = __v")
	WriteBorrowMethod(out, false)
	out.WriteString("; if let Some(__bytes) = __v_guard.as_ref() { format!(\"\\\"{}\\\":\\\"{}\\\"\", go_json_escape(__k), go_base64_encode(__bytes)) } else { format!(\"\\\"{}\\\":null\", go_json_escape(__k)) } }).collect::<Vec<_>>().join(\",\"); ")
	out.WriteString("__json_fields.push(format!(")
	out.WriteString(strconv.Quote(strconv.Quote(field.jsonName) + ":{{{}}}"))
	out.WriteString(", __map_entries));")
	if field.omitEmpty {
		out.WriteString(" } }")
	} else {
		out.WriteString(" } else { __json_fields.push(")
		out.WriteString(strconv.Quote(strconv.Quote(field.jsonName) + ":null"))
		out.WriteString(".to_string()); }")
	}
	out.WriteString(" }")
}

// writeJsonMarshalUnsupported writes json.Marshal's ([]byte, error) for a
// value the lowering cannot encode yet: a tuple of those types whose bytes
// panic with message, so the program builds and stops loudly where Go
// would encode, rather than printing a wrong encoding.
func writeJsonMarshalUnsupported(out *strings.Builder, message string) {
	out.WriteString("(")
	WriteWrapperPrefix(out)
	out.WriteString(goSliceFromStdVec("{ let __unsupported: std::vec::Vec<u8> = panic!(" + strconv.Quote("go2rust: "+message) + "); #[allow(unreachable_code)] __unsupported }"))
	WriteWrapperSuffix(out)
	out.WriteString(", ")
	writeTypedErrorNone(out)
	out.WriteString(")")
}

func transpileJsonMarshal(out *strings.Builder, call *ast.CallExpr) {
	if len(call.Args) == 0 {
		out.WriteString("/* ERROR: json.Marshal requires a value */ unimplemented!()")
		return
	}

	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		out.WriteString("unimplemented!(\"type info required for json.Marshal\")")
		return
	}
	st := typeInfo.GetStructType(call.Args[0])
	if st == nil {
		writeJsonMarshalUnsupported(out, "json.Marshal of a value that is not a struct is not supported yet")
		return
	}
	fields, ok := jsonMarshalStructFields(st)
	if !ok {
		writeJsonMarshalUnsupported(out, "json.Marshal supports struct fields of basic types, []string, map[string]string and map[string][]byte only")
		return
	}

	for _, field := range fields {
		if field.kind == jsonMarshalStringMapField || field.kind == jsonMarshalStringSliceField || field.kind == jsonMarshalByteSliceMapField || field.basicName == "string" {
			NeedJsonEscape()
		}
		if field.kind == jsonMarshalByteSliceMapField {
			NeedBase64()
		}
	}

	out.WriteString("{ let __json_value = ")
	writeJsonMarshalValueBinding(out, call.Args[0])
	out.WriteString("; let mut __json_fields: Vec<String> = Vec::new(); ")
	for _, field := range fields {
		switch field.kind {
		case jsonMarshalBasicField:
			writeJsonBasicFieldPush(out, field)
		case jsonMarshalStringMapField:
			writeJsonStringMapFieldPush(out, field)
		case jsonMarshalStringSliceField:
			writeJsonStringSliceFieldPush(out, field)
		case jsonMarshalByteSliceMapField:
			writeJsonByteSliceMapFieldPush(out, field)
		}
		out.WriteString(" ")
	}
	out.WriteString("let __json = format!(\"{{{}}}\", __json_fields.join(\",\")); (")
	WriteWrapperPrefix(out)
	out.WriteString(goSliceFromStdVec("__json.into_bytes()"))
	WriteWrapperSuffix(out)
	out.WriteString(", ")
	writeTypedErrorNone(out)
	out.WriteString(") }")
}

func transpileMathSqrt(out *strings.Builder, call *ast.CallExpr) {
	transpileMathUnary(out, call, "sqrt")
}

func transpileMathPow(out *strings.Builder, call *ast.CallExpr) {
	transpileMathBinary(out, call, "powf")
}

func transpileMathMax(out *strings.Builder, call *ast.CallExpr) {
	transpileMathBinary(out, call, "max")
}

func transpileMathMin(out *strings.Builder, call *ast.CallExpr) {
	transpileMathBinary(out, call, "min")
}

func transpileMin(out *strings.Builder, call *ast.CallExpr) {
	transpileBuiltinMinMax(out, call, "min")
}

func transpileMax(out *strings.Builder, call *ast.CallExpr) {
	transpileBuiltinMinMax(out, call, "max")
}

func transpileBuiltinMinMax(out *strings.Builder, call *ast.CallExpr, op string) {
	if len(call.Args) == 0 {
		out.WriteString("/* ERROR: ")
		out.WriteString(op)
		out.WriteString(" requires at least one argument */ unimplemented!()")
		return
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		out.WriteString("/* ERROR: Type information required for ")
		out.WriteString(op)
		out.WriteString(" */ unimplemented!()")
		return
	}
	resultType := typeInfo.GetType(call)
	if resultType == nil {
		out.WriteString("/* ERROR: Type information required for ")
		out.WriteString(op)
		out.WriteString(" */ unimplemented!()")
		return
	}
	basic, ok := types.Unalias(resultType).Underlying().(*types.Basic)
	if !ok {
		out.WriteString("/* ERROR: ")
		out.WriteString(op)
		out.WriteString(" requires an ordered basic type */ unimplemented!()")
		return
	}

	// A named scalar such as Celsius is a newtype over a cell: min and max
	// are taken over the values it holds, and the result is a Celsius.
	named, _ := types.Unalias(resultType).(*types.Named)
	if named != nil && !isNamedScalarNewtype(named) {
		named = nil
	}
	args := make([]string, 0, len(call.Args))
	for _, arg := range call.Args {
		var argOut strings.Builder
		if named != nil {
			writeBuiltinMinMaxNamedArg(&argOut, arg, basic)
		} else {
			writeBuiltinMinMaxArg(&argOut, arg, basic)
		}
		args = append(args, argOut.String())
	}
	expr := args[0]
	for _, arg := range args[1:] {
		if basic.Info()&types.IsFloat != 0 {
			expr = builtinFloatMinMax(op, expr, arg)
		} else {
			expr = "std::cmp::" + op + "(" + expr + ", " + arg + ")"
		}
	}
	if named != nil {
		out.WriteString(goTypesNamedTypeToRust(named))
		out.WriteString("(")
		WriteWrapperPrefix(out)
		out.WriteString(expr)
		WriteWrapperSuffix(out)
		out.WriteString(")")
		return
	}
	out.WriteString(expr)
}

// builtinFloatMinMax writes Go's min or max of two floats: NaN when either
// is NaN, and of a negative and a positive zero, the negative one for min
// and the positive one for max. Rust's f64::max returns the operand that is
// not NaN.
func builtinFloatMinMax(op, left, right string) string {
	pick := "__r < __l || (__r == __l && __r.is_sign_negative())"
	if op == "max" {
		pick = "__r > __l || (__r == __l && __r.is_sign_positive())"
	}
	return "{ let __l = " + left + "; let __r = " + right + "; if __l.is_nan() || __r.is_nan() { __l + __r } else if " + pick + " { __r } else { __l } }"
}

func writeBuiltinMinMaxArg(out *strings.Builder, arg ast.Expr, basic *types.Basic) {
	if basic.Kind() == types.String || basic.Kind() == types.UntypedString {
		// A range value bound by reference is a String the result can't
		// move out of.
		writeStringSequenceOwnedValue(out, arg)
		return
	}
	out.WriteString("(")
	writeUnwrappedForFormat(out, arg)
	out.WriteString(" as ")
	out.WriteString(goTypesTypeToRust(basic))
	out.WriteString(")")
}

// writeBuiltinMinMaxNamedArg writes the value an argument of a named
// scalar type holds: a constant as the value, anything else through the
// newtype's handle.
func writeBuiltinMinMaxNamedArg(out *strings.Builder, arg ast.Expr, basic *types.Basic) {
	if basic.Info()&types.IsString != 0 {
		writeStringSequenceValue(out, arg)
		return
	}
	rustType := goTypesTypeToRust(basic)
	if value, ok := constExpressionValue(arg); ok {
		if basic.Info()&types.IsFloat != 0 {
			var lit strings.Builder
			if writeRustFloatLiteral(&lit, value) {
				out.WriteString("(" + lit.String() + " as " + rustType + ")")
				return
			}
		} else if value.Kind() == constant.Int {
			out.WriteString("(" + value.ExactString() + " as " + rustType + ")")
			return
		}
	}
	// The value a named number holds, written as arithmetic on it is: a
	// method's receiver, c in min(c, hi), is already that value, and
	// behind a Mutex each read lets go of its cell at once.
	var primitive strings.Builder
	if basic.Info()&types.IsFloat != 0 && writeNamedFloatPrimitiveExpression(&primitive, arg) {
		out.WriteString(primitive.String())
		return
	}
	if basic.Info()&types.IsInteger != 0 && writeNamedIntegerPrimitiveExpression(&primitive, arg) {
		out.WriteString(primitive.String())
		return
	}
	out.WriteString("(*(")
	writeUnwrappedForFormat(out, arg)
	out.WriteString(").0")
	WriteBorrowMethod(out, false)
	out.WriteString(".as_ref().unwrap()).clone()")
}

func transpileMathUnary(out *strings.Builder, call *ast.CallExpr, method string) {
	if len(call.Args) == 0 {
		return
	}
	WriteWrapperPrefix(out)
	out.WriteString("(")
	writeUnwrappedForFormat(out, call.Args[0])
	out.WriteString(" as f64).")
	out.WriteString(method)
	out.WriteString("()")
	WriteWrapperSuffix(out)
}

func transpileMathBinary(out *strings.Builder, call *ast.CallExpr, method string) {
	if len(call.Args) < 2 {
		return
	}
	WriteWrapperPrefix(out)
	out.WriteString("(")
	writeUnwrappedForFormat(out, call.Args[0])
	out.WriteString(" as f64).")
	out.WriteString(method)
	out.WriteString("(")
	writeUnwrappedForFormat(out, call.Args[1])
	out.WriteString(" as f64)")
	WriteWrapperSuffix(out)
}

func transpileUnsafeSizeof(out *strings.Builder, call *ast.CallExpr) {
	transpileUnsafeTypeSizeCall(out, call, "Sizeof", "size_of")
}

func transpileUnsafeAlignof(out *strings.Builder, call *ast.CallExpr) {
	transpileUnsafeTypeSizeCall(out, call, "Alignof", "align_of")
}

func transpileUnsafeTypeSizeCall(out *strings.Builder, call *ast.CallExpr, goFunc string, rustFunc string) {
	WriteWrapperPrefix(out)
	if len(call.Args) == 0 {
		out.WriteString("/* ERROR: unsafe.")
		out.WriteString(goFunc)
		out.WriteString(" requires an argument */ unimplemented!()")
		WriteWrapperSuffix(out)
		return
	}

	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		out.WriteString("unimplemented!(\"type info required for unsafe.")
		out.WriteString(goFunc)
		out.WriteString("\")")
		WriteWrapperSuffix(out)
		return
	}

	argType := typeInfo.GetType(call.Args[0])
	if argType == nil {
		out.WriteString("unimplemented!(\"type info required for unsafe.")
		out.WriteString(goFunc)
		out.WriteString("\")")
		WriteWrapperSuffix(out)
		return
	}

	out.WriteString("std::mem::")
	out.WriteString(rustFunc)
	out.WriteString("::<")
	out.WriteString(goTypesTypeToRust(argType))
	out.WriteString(">()")
	WriteWrapperSuffix(out)
}

func unwrapStoredRustType(rustType string) string {
	rustType = strings.TrimPrefix(rustType, "&")
	for {
		switch {
		case strings.HasPrefix(rustType, "Rc<RefCell<Option<") && strings.HasSuffix(rustType, ">>>"):
			rustType = strings.TrimSuffix(strings.TrimPrefix(rustType, "Rc<RefCell<Option<"), ">>>")
		case strings.HasPrefix(rustType, "Arc<GoCell<Option<") && strings.HasSuffix(rustType, ">>>"):
			rustType = strings.TrimSuffix(strings.TrimPrefix(rustType, "Arc<GoCell<Option<"), ">>>")
		default:
			return rustType
		}
	}
}

func transpileUnsafeOffsetof(out *strings.Builder, call *ast.CallExpr) {
	var value strings.Builder
	writeConstUnsafeOffsetofCall(&value, call)
	if NeedsConcurrentWrapper() {
		TrackImport("Arc")
		TrackImport("Mutex")
		out.WriteString("Arc::new(GoCell::new(Some(")
		out.WriteString(value.String())
		out.WriteString(")))")
		return
	}
	TrackImport("Rc")
	TrackImport("RefCell")
	out.WriteString("Rc::new(RefCell::new(Some(")
	out.WriteString(value.String())
	out.WriteString(")))")
}

func transpileUnsafeAdd(out *strings.Builder, call *ast.CallExpr) {
	if writeUnsafeAddPointerArithmetic(out, call) {
		return
	}
	transpileUnsupportedUnsafeIntrinsic(out, call, "Add")
}

func writeUnsafeAddPointerArithmetic(out *strings.Builder, call *ast.CallExpr) bool {
	if call == nil || len(call.Args) != 2 {
		return false
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		return false
	}
	if !isUnsafePointerLikeType(typeInfo.GetType(call)) || !isUnsafePointerLikeType(typeInfo.GetType(call.Args[0])) {
		return false
	}
	WriteWrapperPrefix(out)
	out.WriteString("{ let __base = ")
	writeUnsafePointerRawAddress(out, call.Args[0])
	out.WriteString("; let __offset = ")
	writeNumericConversionValue(out, call.Args[1])
	out.WriteString(" as usize; __base.wrapping_add(__offset) }")
	WriteWrapperSuffix(out)
	return true
}

func transpileUnsafeSlice(out *strings.Builder, call *ast.CallExpr) {
	if writeUnsafeSliceFromStringData(out, call) {
		return
	}
	transpileUnsupportedUnsafeIntrinsic(out, call, "Slice")
}

func transpileUnsafeString(out *strings.Builder, call *ast.CallExpr) {
	if writeUnsafeStringFromSliceData(out, call) {
		return
	}
	if writeUnsafeStringFromByteSliceAddress(out, call) {
		return
	}
	transpileUnsupportedUnsafeIntrinsic(out, call, "String")
}

func transpileUnsafeSliceData(out *strings.Builder, call *ast.CallExpr) {
	transpileUnsupportedUnsafeIntrinsic(out, call, "SliceData")
}

func transpileUnsafeStringData(out *strings.Builder, call *ast.CallExpr) {
	transpileUnsupportedUnsafeIntrinsic(out, call, "StringData")
}

func transpileUnsupportedUnsafeIntrinsic(out *strings.Builder, call *ast.CallExpr, goFunc string) {
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		WriteWrapperPrefix(out)
		out.WriteString("unimplemented!(\"type info required for unsafe.")
		out.WriteString(goFunc)
		out.WriteString("\")")
		WriteWrapperSuffix(out)
		return
	}
	resultType := typeInfo.GetType(call)
	if resultType == nil {
		WriteWrapperPrefix(out)
		out.WriteString("unimplemented!(\"type info required for unsafe.")
		out.WriteString(goFunc)
		out.WriteString("\")")
		WriteWrapperSuffix(out)
		return
	}
	out.WriteString("{ let __go_unsafe_result: ")
	out.WriteString(goTypesReturnTypeToRust(resultType))
	out.WriteString(" = unimplemented!(\"unsafe.")
	out.WriteString(goFunc)
	out.WriteString(" requires unsafe intrinsic support\"); __go_unsafe_result }")
}

func writeUnsafeStringFromByteSliceAddress(out *strings.Builder, call *ast.CallExpr) bool {
	if len(call.Args) != 2 {
		return false
	}
	indexExpr, ok := addressOfIndexExpr(call.Args[0])
	if !ok {
		return false
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		WriteWrapperPrefix(out)
		out.WriteString(`unimplemented!("type info required for unsafe.String byte-slice address")`)
		WriteWrapperSuffix(out)
		return true
	}
	seqType := typeInfo.GetType(indexExpr.X)
	if seqType == nil {
		WriteWrapperPrefix(out)
		out.WriteString(`unimplemented!("type info required for unsafe.String byte-slice address")`)
		WriteWrapperSuffix(out)
		return true
	}
	sliceType, ok := types.Unalias(seqType).Underlying().(*types.Slice)
	if !ok || !isByteType(sliceType.Elem()) {
		return false
	}

	WriteWrapperPrefix(out)
	out.WriteString("{ let __bytes_holder = ")
	TranspileExpressionContext(out, indexExpr.X, LValue)
	out.WriteString(".clone(); let __bytes_guard = __bytes_holder")
	WriteBorrowMethod(out, false)
	out.WriteString("; let __bytes = __bytes_guard.as_ref().unwrap(); let __start = ")
	writeExpressionAsUsize(out, indexExpr.Index)
	out.WriteString("; let __len = ")
	if unsafeStringLengthUsesBorrowedSlice(call.Args[1], indexExpr.X) {
		out.WriteString("__bytes.len()")
	} else {
		writeExpressionAsUsize(out, call.Args[1])
	}
	out.WriteString("; let __end = __start + __len; String::from_utf8(__bytes[__start..__end].to_vec()).unwrap() }")
	WriteWrapperSuffix(out)
	return true
}

func unsafeStringLengthUsesBorrowedSlice(length ast.Expr, slice ast.Expr) bool {
	call, ok := unwrapParens(length).(*ast.CallExpr)
	if !ok || len(call.Args) != 1 || !isBareBuiltinCallName(call, "len") {
		return false
	}
	return sameExpressionSyntax(call.Args[0], slice)
}

func writeUnsafeStringFromSliceData(out *strings.Builder, call *ast.CallExpr) bool {
	if call == nil || len(call.Args) != 2 {
		return false
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		return false
	}
	sliceExpr, ok := unsafeSliceDataCallArg(call.Args[0], typeInfo)
	if !ok {
		return false
	}
	resultType := typeInfo.GetType(call)
	sliceType := typeInfo.GetType(sliceExpr)
	if resultType == nil || sliceType == nil {
		WriteWrapperPrefix(out)
		out.WriteString(`unimplemented!("type info required for unsafe.String slice-data source")`)
		WriteWrapperSuffix(out)
		return true
	}
	if !typeInfo.IsString(call) {
		return false
	}
	slice, ok := types.Unalias(sliceType).Underlying().(*types.Slice)
	if !ok || !isByteType(slice.Elem()) {
		return false
	}

	WriteWrapperPrefix(out)
	out.WriteString("{ let __bytes_holder = ")
	if _, _, ok := namedSliceTypeForExpr(sliceExpr); ok {
		writeNamedSliceInnerHandleClone(out, sliceExpr)
	} else {
		TranspileExpressionContext(out, sliceExpr, LValue)
		out.WriteString(".clone()")
	}
	out.WriteString("; let __bytes_guard = __bytes_holder")
	WriteBorrowMethod(out, false)
	out.WriteString("; let __bytes = __bytes_guard.as_ref().unwrap(); let __len = ")
	if unsafeStringLengthUsesBorrowedSlice(call.Args[1], sliceExpr) {
		out.WriteString("__bytes.len()")
	} else {
		writeExpressionAsUsize(out, call.Args[1])
	}
	out.WriteString("; String::from_utf8(__bytes[..__len].to_vec()).unwrap() }")
	WriteWrapperSuffix(out)
	return true
}

func writeUnsafeSliceFromStringData(out *strings.Builder, call *ast.CallExpr) bool {
	if call == nil || len(call.Args) != 2 {
		return false
	}
	stringDataCall, ok := unwrapParens(call.Args[0]).(*ast.CallExpr)
	if !ok || len(stringDataCall.Args) != 1 {
		return false
	}
	key, ok := stdlibCallKey(stringDataCall.Fun)
	if !ok || key != "unsafe.StringData" {
		return false
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		WriteWrapperPrefix(out)
		out.WriteString(`unimplemented!("type info required for unsafe.Slice string-data source")`)
		WriteWrapperSuffix(out)
		return true
	}
	resultType := typeInfo.GetType(call)
	if resultType == nil {
		WriteWrapperPrefix(out)
		out.WriteString(`unimplemented!("type info required for unsafe.Slice string-data source")`)
		WriteWrapperSuffix(out)
		return true
	}
	sliceType, ok := types.Unalias(resultType).Underlying().(*types.Slice)
	if !ok || !isByteType(sliceType.Elem()) || !typeInfo.IsString(stringDataCall.Args[0]) {
		return false
	}

	WriteWrapperPrefix(out)
	out.WriteString("{ let __string_holder = ")
	TranspileExpressionContext(out, stringDataCall.Args[0], LValue)
	out.WriteString(".clone(); let __string_guard = __string_holder")
	WriteBorrowMethod(out, false)
	out.WriteString("; let __string = __string_guard.as_ref().unwrap(); let __len = ")
	if unsafeStringLengthUsesBorrowedSlice(call.Args[1], stringDataCall.Args[0]) {
		out.WriteString("__string.len()")
	} else {
		writeExpressionAsUsize(out, call.Args[1])
	}
	out.WriteString("; __string.as_bytes()[..__len]" + sliceToVecMethod() + " }")
	WriteWrapperSuffix(out)
	return true
}

func transpileRandSeed(out *strings.Builder, call *ast.CallExpr) {
	NeedGoRand()
	out.WriteString("go_rand_seed(")
	if len(call.Args) > 0 {
		writeUnwrappedForFormat(out, call.Args[0])
	} else {
		out.WriteString("1")
	}
	out.WriteString(" as i64)")
}

func transpileRandIntn(out *strings.Builder, call *ast.CallExpr) {
	NeedGoRand()
	WriteWrapperPrefix(out)
	out.WriteString("go_rand_intn(")
	if len(call.Args) > 0 {
		writeUnwrappedForFormat(out, call.Args[0])
	} else {
		out.WriteString("0")
	}
	out.WriteString(" as i64)")
	WriteWrapperSuffix(out)
}

func transpileRandFloat64(out *strings.Builder, call *ast.CallExpr) {
	NeedGoRand()
	WriteWrapperPrefix(out)
	out.WriteString("go_rand_float64()")
	WriteWrapperSuffix(out)
}

func writeTypedErrorNone(out *strings.Builder) {
	TrackImport("Error")
	if NeedsConcurrentWrapper() {
		TrackImport("Arc")
		TrackImport("Mutex")
		out.WriteString("Arc::new(GoCell::new(" + rustNoErrorPayload() + "))")
		return
	}
	TrackImport("Rc")
	TrackImport("RefCell")
	out.WriteString("Rc::new(RefCell::new(" + rustNoErrorPayload() + "))")
}

func appendExpandsStringIntoByteSlice(call *ast.CallExpr) bool {
	if call == nil || !call.Ellipsis.IsValid() || len(call.Args) != 2 {
		return false
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		return false
	}
	return typeInfo.IsByteSliceOrArray(call.Args[0]) && typeInfo.IsString(call.Args[1])
}

func isBuiltinAppendCall(call *ast.CallExpr) bool {
	if call == nil {
		return false
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.info == nil {
		return false
	}
	ident, ok := call.Fun.(*ast.Ident)
	if !ok {
		return false
	}
	obj, ok := typeInfo.info.Uses[ident]
	if !ok {
		return false
	}
	builtin, ok := obj.(*types.Builtin)
	return ok && builtin.Name() == "append"
}

func appendCallReturnsBareIndexedSlice(call *ast.CallExpr) bool {
	if !isBuiltinAppendCall(call) || len(call.Args) == 0 {
		return false
	}
	// An append to a defined slice type, element or not, makes a new
	// value of the type in its own cell (transpileNamedSliceAppend).
	if len(call.Args) >= 2 {
		if _, _, named := namedSliceTypeForExpr(call.Args[0]); named {
			return false
		}
	}
	indexExpr, ok := call.Args[0].(*ast.IndexExpr)
	if !ok {
		return false
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.IsMap(indexExpr.X) {
		return false
	}
	targetType := typeInfo.GetType(indexExpr)
	if targetType == nil {
		return false
	}
	if _, ok := types.Unalias(targetType).Underlying().(*types.Slice); !ok {
		return false
	}
	containerType := typeInfo.GetType(indexExpr.X)
	if containerType == nil {
		return false
	}
	switch types.Unalias(containerType).Underlying().(type) {
	case *types.Array, *types.Slice:
		return true
	default:
		return false
	}
}

func appendPointerToSliceDerefTarget(expr ast.Expr) (*ast.StarExpr, bool) {
	star, ok := unwrapParens(expr).(*ast.StarExpr)
	if !ok {
		return nil, false
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		return nil, false
	}
	if _, ok := coreUnderlyingType(typeInfo.GetType(star)).(*types.Slice); !ok {
		return nil, false
	}
	ptr, ok := types.Unalias(typeInfo.GetType(star.X)).Underlying().(*types.Pointer)
	if !ok {
		return nil, false
	}
	if _, ok := coreUnderlyingType(ptr.Elem()).(*types.Slice); !ok {
		return nil, false
	}
	return star, true
}

func writeNilSliceAppendTarget(out *strings.Builder, expr ast.Expr) bool {
	call, ok := expr.(*ast.CallExpr)
	if !ok || len(call.Args) != 1 {
		return false
	}
	ident, ok := call.Args[0].(*ast.Ident)
	if !ok || ident.Name != "nil" {
		return false
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil || !typeInfo.IsTypeConversion(call) {
		return false
	}
	typ := typeInfo.GetType(call)
	if typ == nil {
		return false
	}
	if _, ok := types.Unalias(typ).Underlying().(*types.Slice); !ok {
		return false
	}
	WriteWrappedNone(out)
	return true
}

func writeConcreteLocalInterfaceValue(out *strings.Builder, expr ast.Expr, expected types.Type, ifaceName string) bool {
	typeInfo := GetTypeInfo()
	if typeInfo == nil || expected == nil || expr == nil {
		return false
	}
	sourceType := typeInfo.GetType(expr)
	if sourceType == nil {
		return false
	}
	if _, ok := transpiledNamedInterfaceTypeNameFromTypes(sourceType); ok {
		return false
	}
	targetNamed, ok := types.Unalias(expected).(*types.Named)
	if !ok {
		return false
	}
	targetInterface, ok := targetNamed.Underlying().(*types.Interface)
	if !ok {
		return false
	}
	targetInterface.Complete()
	if !types.Implements(sourceType, targetInterface) {
		return false
	}
	out.WriteString("Box::new(")
	if funcTypeName, ok := functionTypeAliasNameFromTypes(sourceType); ok {
		out.WriteString(functionTypeInterfaceWrapperName(funcTypeName, ifaceName))
		out.WriteString("(")
		writeFunctionTypeAliasInnerValue(out, expr)
		out.WriteString(")")
	} else if wrapper, ok := importedFunctionTypeInterfaceWrapper(sourceType, targetNamed); ok {
		// A defined func type of another package, handlers.Func: its
		// package writes the wrapper that implements the interface.
		out.WriteString(wrapper)
		out.WriteString("(")
		writeFunctionTypeAliasInnerValue(out, expr)
		out.WriteString(")")
	} else if writePointerLocalInterfaceWrapperValue(out, expr, expected, ifaceName) {
		// Pointer dynamic values compare by handle identity when stored in an interface.
	} else if writeCurrentPackagePointerTranspiledInterfaceWrapperValue(out, expr, expected) {
		// Current-package pointers implementing source-mapped interfaces need the same identity wrapper.
	} else if writeSourceMappedPointerInterfaceWrapperValue(out, expr, expected) {
		// Imported source-mapped pointer dynamic values must keep their *T identity.
	} else if writeLocalInterfaceConstConcreteValue(out, expr, expected) {
		// A constant, return EOF for a const EOF Kind, is a value of its
		// type, which no variable holds.
	} else if ident, ok := expr.(*ast.Ident); ok && isCurrentReceiverIdent(ident) {
		out.WriteString(currentReceiverRustName())
		out.WriteString(".clone()")
	} else if globalIdent, ok := packageGlobalPointerIdent(expr); ok {
		writePackageGlobalPointerPointeeClone(out, globalIdent)
	} else if ident, ok := expr.(*ast.Ident); ok && ident.Name != "_" && ident.Name != "nil" && !isVarBare(ident.Name) {
		// The interface holds a copy of the variable's value: a struct's
		// fields get cells of their own, so a later write to the variable
		// leaves the interface's value alone.
		out.WriteString("(*")
		TranspileExpressionContext(out, expr, LValue)
		WriteBorrowMethod(out, false)
		out.WriteString(".as_ref().unwrap())")
		out.WriteString(goValueCopyCallForType(sourceType))
	} else if ident, ok := expr.(*ast.Ident); ok && rangeVarIsUncelled(ident) && writeOwnedRangeValue(out, ident) {
		// for _, u := range units { ds = append(ds, u) }: a copy of the
		// element the variable refers to.
	} else if writeDerefInterfaceValueCopy(out, expr) {
		// *p goes in as a copy of the value p points to.
	} else if typeInfo.ReturnsWrappedValue(expr) || typeInfo.IsPointer(expr) {
		out.WriteString("(*")
		TranspileExpressionContext(out, expr, LValue)
		WriteBorrowMethod(out, false)
		out.WriteString(".as_ref().unwrap())")
		if _, isCall := unwrapParens(expr).(*ast.CallExpr); !isCall && !typeInfo.IsPointer(expr) {
			// A field read where it is held, as us[0].Base.
			out.WriteString(goValueCopyCallForType(sourceType))
		} else {
			out.WriteString(".clone()")
		}
	} else if copyCall, ok := indexedElementValueCopyCall(expr); ok {
		// An element goes in as a copy of its own.
		writeExpressionWithGoCopy(out, expr, copyCall)
	} else {
		TranspileExpression(out, expr)
	}
	out.WriteString(") as ")
	out.WriteString(rustLocalInterfaceTraitObject(ifaceName))
	return true
}

// writeLocalInterfaceHandleClone writes the handle of an interface value that
// is stored somewhere new: an element, a map value, a field, a variable. When
// the value is read from a variable, a field or an element, the new place
// gets a handle of its own holding a copy of the value. Sharing the handle
// made a later assignment to the variable change the stored copy too.
func writeLocalInterfaceHandleClone(out *strings.Builder, expr ast.Expr) {
	if interfaceValueIsStoredInPlace(expr) {
		writeLocalInterfaceValueCopy(out, expr)
		return
	}
	writeLocalInterfaceHandleShare(out, expr)
}

// writeLocalInterfaceHandleShare writes a second handle on the interface
// value's cell. It is right where the value is read out of the handle at
// once, as an assignment does.
func writeLocalInterfaceHandleShare(out *strings.Builder, expr ast.Expr) {
	if ident, ok := expr.(*ast.Ident); ok {
		name := RustIdentForUse(ident)
		if currentCaptureRenames != nil {
			if renamed, exists := currentCaptureRenames[ident.Name]; exists {
				name = RustLocalIdent(renamed)
			}
		}
		if varType, isRangeVar := rangeLoopVars[ident.Name]; isRangeVar &&
			(strings.HasPrefix(varType, "&Rc<") || strings.HasPrefix(varType, "&Arc<")) {
			out.WriteString("(*")
			out.WriteString(name)
			out.WriteString(").clone()")
			return
		}
	}
	TranspileExpressionContext(out, expr, LValue)
	out.WriteString(".clone()")
}

func writeLocalInterfaceWrappedValue(out *strings.Builder, expr ast.Expr, expectedType types.Type) bool {
	if expectedType == nil {
		return false
	}
	ifaceName, ok := transpiledNamedInterfaceTypeNameFromTypes(expectedType)
	if !ok {
		return false
	}
	if ident, ok := expr.(*ast.Ident); ok && ident.Name == "nil" {
		WriteWrappedNone(out)
		return true
	}
	if isBareLocalInterfaceValue(expr) {
		WriteWrapperPrefix(out)
		writeLocalInterfaceBareClone(out, expr)
		WriteWrapperSuffix(out)
		return true
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		return false
	}
	exprType := typeInfo.GetType(expr)
	if exprType == nil {
		return false
	}
	if writeInterfaceValueForInterfaceSlot(out, expr, ifaceName, expectedType, func() {
		writeLocalInterfaceHandleShare(out, expr)
	}) {
		return true
	}
	if types.AssignableTo(exprType, expectedType) {
		WriteWrapperPrefix(out)
		if !writeConcreteLocalInterfaceValue(out, expr, expectedType, ifaceName) {
			return false
		}
		WriteWrapperSuffix(out)
		return true
	}
	return false
}

func writeLocalInterfaceSliceElementValue(out *strings.Builder, expr ast.Expr, elemType types.Type) bool {
	return writeLocalInterfaceWrappedValue(out, expr, elemType)
}

func appendExtendShouldUseMultiline(args []ast.Expr) bool {
	if !NeedsConcurrentWrapper() {
		return false
	}
	if callArgumentsShouldUseMultiline(args) {
		return true
	}
	if len(args) < 4 {
		return false
	}
	for _, arg := range args {
		if compositeLiteralElementIsComplex(arg) {
			return true
		}
	}
	return false
}

// writeAppendElementsVec writes the appended values of "append(s, a, b)" as
// one vec![...].
func writeAppendElementsVec(out *strings.Builder, args []ast.Expr, writeAppendElement func(ast.Expr)) {
	if !appendExtendShouldUseMultiline(args) {
		out.WriteString("vec![")
		for i, arg := range args {
			if i > 0 {
				out.WriteString(", ")
			}
			writeAppendElement(arg)
		}
		out.WriteString("]")
		return
	}

	indent := currentLineIndent(out)
	out.WriteString("vec![\n")
	for _, arg := range args {
		out.WriteString(indent)
		out.WriteString("    ")
		writeAppendElement(arg)
		out.WriteString(",\n")
	}
	out.WriteString(indent)
	out.WriteString("]")
}

func transpileAppend(out *strings.Builder, call *ast.CallExpr) {
	// append(s) appends nothing: it is s, a new header that shares s's
	// array, in a cell of its own as any append's result is.
	if len(call.Args) == 1 && !call.Ellipsis.IsValid() {
		if typeInfo := GetTypeInfo(); typeInfo != nil && isDefinedCollectionType(typeInfo.GetType(call.Args[0])) {
			// A defined slice type's value is its own newtype: a copy of
			// the variable's, or the literal itself.
			WriteWrapperPrefix(out)
			if !writeDefinedCollectionOwnedValue(out, call.Args[0]) {
				TranspileExpression(out, call.Args[0])
			}
			WriteWrapperSuffix(out)
			return
		}
		if !writeGoSliceFreshCellFromVariable(out, call.Args[0]) {
			TranspileExpression(out, call.Args[0])
		}
		return
	}
	if len(call.Args) >= 2 {
		if transpileNamedSliceAppend(out, call) {
			return
		}
		writeAppendElement := func(expr ast.Expr) {
			// A local []*T that holds pointers to slice elements holds
			// GoPtr<T> values (DEV-131).
			if elemRustType, ok := sliceElemPtrSliceCandidateForExpr(call.Args[0]); ok && writeSliceElemPtrSliceSlotValue(out, expr, elemRustType) {
				return
			}
			var elemType types.Type
			if typeInfo := GetTypeInfo(); typeInfo != nil {
				elemType = typeInfo.GetSliceElemType(call.Args[0])
				// A nil element whose slot is a bare (slice) value — e.g.
				// append([][]T, nil), where the inner []T is stored as a raw Vec —
				// is the element's zero value, not a wrapped None to deref.
				if nilIdent, ok := expr.(*ast.Ident); ok && nilIdent.Name == "nil" && elemType != nil {
					if _, isSlice := types.Unalias(elemType).Underlying().(*types.Slice); isSlice {
						out.WriteString("Default::default()")
						return
					}
					if _, isPointer := types.Unalias(elemType).Underlying().(*types.Pointer); isPointer {
						WriteWrappedNone(out)
						return
					}
				}
				if isGoErrorType(elemType) && writeGoErrorHandleValue(out, expr) {
					return
				}
				// append(s, m) to a []map: the element shares m's handle.
				if writeMapHandleElementValue(out, expr, elemType) {
					return
				}
				if writeNilStdlibInterfaceBareValue(out, expr, elemType) {
					return
				}
				if isEmptyInterfaceType(elemType) && !isEmptyInterfaceValueExpr(expr) {
					writeBareAnyBox(out, expr)
					return
				}
				// An interface value appended to a []interface{} is copied
				// into a box of its own. A box cannot be cloned, so the
				// generic clone below did not compile.
				if isEmptyInterfaceType(elemType) && writeExistingAnyBoxClone(out, expr) {
					return
				}
				if writeStdlibInterfaceBareConversion(out, expr, elemType) {
					return
				}
				if elemType != nil {
					if _, ok := types.Unalias(elemType).Underlying().(*types.Pointer); ok {
						if writePointerHandleCallArgument(out, expr, elemType) {
							return
						}
					}
					if _, ok := transpiledNamedInterfaceTypeNameFromTypes(elemType); ok {
						if writeLocalInterfaceSliceElementValue(out, expr, elemType) {
							return
						}
					}
					if typeIsRegisteredBareStructAlias(elemType) {
						writeBareStructAliasValue(out, expr)
						return
					}
				}
				if callExpr, ok := expr.(*ast.CallExpr); ok && typeInfo.ReturnsWrappedValue(callExpr) && !callReturnsBareChannelValue(callExpr) {
					if compositeLiteralElementKeepsHandle(elemType) {
						TranspileExpression(out, expr)
						return
					}
					out.WriteString("(*")
					TranspileExpression(out, expr)
					WriteBorrowMethod(out, false)
					out.WriteString(".as_ref().unwrap()).clone()")
					return
				}
				if elemType != nil {
					if writeLocalInterfaceSliceElementValue(out, expr, elemType) {
						return
					}
					if isFunctionSignatureType(elemType) && writeFunctionValueHandle(out, expr) {
						return
					}
					if writeLenCapCallArgumentForExpectedType(out, expr, elemType) {
						return
					}
					if writeRangeIndexForExpectedType(out, expr, elemType) {
						return
					}
					if writeRangeCharForExpectedType(out, expr, elemType) {
						return
					}
					if writeBareFixedArrayCompositeLiteral(out, expr, elemType) {
						return
					}
					if writeConstExpressionForExpectedGoType(out, expr, elemType) {
						return
					}
					if basic, ok := types.Unalias(elemType).Underlying().(*types.Basic); ok && basic.Kind() == types.String {
						if sliceExpr, ok := expr.(*ast.SliceExpr); ok && typeInfo.IsString(expr) {
							if isNamedStringNewtype(typeInfo.GetType(expr)) {
								// k[1:] of a type Key string is the Key itself.
								TranspileExpression(out, expr)
								return
							}
							writeStringSliceValue(out, sliceExpr.X, sliceExpr.Low, sliceExpr.High)
							return
						}
						if writeRangeStringValue(out, expr) {
							return
						}
					}
					if writeWrappedRangeValueForExpectedType(out, expr, elemType) {
						return
					}
					if _, isNamed := types.Unalias(elemType).(*types.Named); !isNamed {
						if _, ok := types.Unalias(elemType).Underlying().(*types.Slice); ok {
							// append(all, v) with v a nil []T appends a
							// nil slice, whose cell holds nothing.
							writeUnwrappedSliceCloneOrEmpty(out, expr)
							return
						}
					}
					if _, ok := transpiledNamedInterfaceTypeNameFromTypes(elemType); ok && isBareLocalInterfaceValue(expr) {
						writeLocalInterfaceBareClone(out, expr)
						return
					}
					if ifaceName, ok := transpiledNamedInterfaceTypeNameFromTypes(elemType); ok && writeConcreteLocalInterfaceValue(out, expr, elemType, ifaceName) {
						return
					}
					if _, ok := types.Unalias(elemType).Underlying().(*types.Pointer); ok && typeInfo.IsPointer(expr) {
						TranspileExpressionContext(out, expr, LValue)
						out.WriteString(".clone()")
						return
					}
					// A channel variable stays usable after it is appended:
					// the slice gets another handle on the same channel.
					if _, ok := types.Unalias(elemType).Underlying().(*types.Chan); ok {
						if _, isCall := unwrapParens(expr).(*ast.CallExpr); !isCall {
							writeChannelExpression(out, expr)
							out.WriteString(".clone()")
							return
						}
					}
				}
			}
			if elemRustType, ok := trackedRangeElemRustType(call.Args[0]); ok && writeWrappedRangeValueForRustElemType(out, expr, elemRustType) {
				return
			}
			if ident, ok := expr.(*ast.Ident); ok {
				if writeOwnedRangeValue(out, ident) {
					return
				}
			}
			if !writeOwnedExpressionValue(out, expr) {
				TranspileExpression(out, expr)
			}
		}
		writeAppendTarget := func(expr ast.Expr) {
			if writeNilSliceAppendTarget(out, expr) {
				return
			}
			if callExpr, ok := expr.(*ast.CallExpr); ok && sourceTypeParamSliceCallReturnsConcreteSlice(callExpr) {
				writeSourceTypeParamSliceCallAsConcreteSlice(out, callExpr)
				return
			}
			if star, ok := appendPointerToSliceDerefTarget(expr); ok {
				if ident, ok := unwrapParens(star.X).(*ast.Ident); ok && isSliceElemPtrVar(ident.Name) {
					// *line, where line := &lines[i]: a handle of the
					// element's value, which append copies from.
					WriteWrapperPrefix(out)
					writeSliceElemPtrDerefRead(out, ident)
					WriteWrapperSuffix(out)
					return
				}
				TranspileExpressionContext(out, star.X, LValue)
				return
			}
			if ident, ok := expr.(*ast.Ident); ok {
				if writeCurrentReceiverStorage(out, ident) {
					return
				}
				varName := RustIdentForUse(ident)
				if currentCaptureRenames != nil {
					if renamed, exists := currentCaptureRenames[ident.Name]; exists {
						varName = RustLocalIdent(renamed)
					}
				}
				out.WriteString(varName)
				return
			}
			// x.([]any) is the slice itself: append takes a handle of it,
			// which shares its elements.
			if assertion, ok := unwrapParens(expr).(*ast.TypeAssertExpr); ok && isBareAnySliceAssertion(assertion) {
				WriteWrapperPrefix(out)
				TranspileExpression(out, expr)
				WriteWrapperSuffix(out)
				return
			}
			switch expr.(type) {
			case *ast.SelectorExpr, *ast.IndexExpr:
				TranspileExpressionContext(out, expr, LValue)
			default:
				TranspileExpression(out, expr)
			}
		}
		writeAppendExpansionSource := func(expr ast.Expr) {
			if appendExpandsStringIntoByteSlice(call) {
				writeOwnedStringStdlibArg(out, expr)
				out.WriteString(stringBytesMethod(expr) + ".iter().cloned()")
			} else if typeInfo := GetTypeInfo(); typeInfo != nil && isExpressionResultBare(expr) {
				if typ := typeInfo.GetType(expr); typ != nil {
					if _, ok := types.Unalias(typ).Underlying().(*types.Slice); ok {
						TranspileExpression(out, expr)
						out.WriteString(goElementCopyIter(expr))
						return
					}
				}
			} else {
				writeSliceCloneOrEmpty(out, expr)
				out.WriteString(goElementCopyIter(expr))
			}
		}
		// writeAppendedValues evaluates what is appended into a local and
		// returns the call that adds it to the target. It runs before the
		// target is locked for writing: the values may read the target
		// ("append(s, s[0])", "append(s, len(s))", "append(s, s...)"), and a
		// read under the write lock panics, or hangs in a program with
		// goroutines.
		writeAppendedValuesRaw := func() string {
			if call.Ellipsis.IsValid() {
				// Slice expansion: append(dst, src...) → extend from src.
				// Go also permits append([]byte, string...), which expands bytes.
				out.WriteString("let __append_values: Vec<_> = ")
				writeAppendExpansionSource(call.Args[1])
				out.WriteString(".collect(); ")
				return ".extend(__append_values)"
			}
			if len(call.Args) == 2 {
				out.WriteString("let __append_value = ")
				writeAppendElement(call.Args[1])
				out.WriteString("; ")
				return ".push(__append_value)"
			}
			out.WriteString("let __append_values = ")
			writeAppendElementsVec(out, call.Args[1:], writeAppendElement)
			out.WriteString("; ")
			return ".extend(__append_values)"
		}
		writeAppendedValues := func() string {
			return appendStoreCopyingElements(call, writeAppendedValuesRaw())
		}
		writeIndexedSliceAppend := func(indexExpr *ast.IndexExpr) bool {
			if !appendCallReturnsBareIndexedSlice(call) {
				return false
			}
			// g[1] of "type grid [2][]int" is an element of the array
			// inside the newtype, not of the newtype (#589).
			writeHandle := func() {
				if isNamedArrayExpression(indexExpr.X) && writeNamedArrayInnerHandleClone(out, indexExpr.X) {
					return
				}
				if isNamedSliceExpression(indexExpr.X) {
					writeNamedSliceInnerHandleClone(out, indexExpr.X)
					return
				}
				TranspileExpressionContext(out, indexExpr.X, LValue)
			}
			writeMutableTarget := func() {
				out.WriteString("(*")
				writeHandle()
				WriteBorrowMethod(out, true)
				out.WriteString(".as_mut().unwrap())[__append_idx]")
			}
			writeReadTarget := func() {
				out.WriteString("(*")
				writeHandle()
				WriteBorrowMethod(out, false)
				out.WriteString(".as_ref().unwrap())[__append_idx]")
			}
			// Go's order: the index of the target, then the appended values.
			out.WriteString("{ let __append_idx = ")
			writeExpressionAsUsize(out, indexExpr.Index)
			out.WriteString("; ")
			store := writeAppendedValues()
			if goSliceModeEnabled() {
				// A new header; the element keeps its own.
				out.WriteString("let mut __appended = ")
				writeReadTarget()
				out.WriteString(".clone(); __appended")
				out.WriteString(store)
				out.WriteString("; __appended }")
				return true
			}
			writeMutableTarget()
			out.WriteString(store)
			out.WriteString("; ")
			writeReadTarget()
			out.WriteString(".clone() }")
			return true
		}
		writeMapIndexSliceAppend := func(indexExpr *ast.IndexExpr) bool {
			typeInfo := GetTypeInfo()
			if typeInfo == nil || !typeInfo.IsMap(indexExpr.X) {
				return false
			}
			keyType, valueType := typeInfo.GetMapTypes(indexExpr.X)
			if valueType == nil {
				return false
			}
			if _, ok := types.Unalias(valueType).Underlying().(*types.Slice); !ok {
				return false
			}
			writeMapHandleClone := func() {
				if isNamedMapExpression(indexExpr.X) {
					writeNamedMapInnerHandleClone(out, indexExpr.X)
					return
				}
				writeMapHandleForOp(out, indexExpr.X)
				out.WriteString(".clone()")
			}
			// Go's order: the map and the key of the target, then the
			// appended values. The lookup lets go of the map before the
			// values are evaluated, and __slice is locked only after them.
			// The key is evaluated before the map is read, as Go does even
			// when the map is nil, and a nil map reads as empty: its value
			// is a nil slice.
			out.WriteString("{ let __slice = { let __map_holder = ")
			writeMapHandleClone()
			out.WriteString("; let __lookup_key = ")
			writeMapLookupKeyWithType(out, indexExpr.Index, keyType)
			out.WriteString("; let __map_guard = __map_holder")
			WriteBorrowMethod(out, false)
			out.WriteString("; __map_guard.as_ref().and_then(|__map| __map.get(__lookup_key).cloned()).unwrap_or_else(|| ")
			WriteWrappedNone(out)
			out.WriteString(") }; ")
			store := writeAppendedValues()
			if goSliceModeEnabled() {
				// A new header in a new cell; the map's value keeps its own.
				out.WriteString("let mut __appended = (*__slice")
				WriteBorrowMethod(out, false)
				out.WriteString(").clone().unwrap_or_default(); __appended")
				out.WriteString(store)
				out.WriteString("; ")
				WriteWrapperPrefix(out)
				out.WriteString("__appended")
				WriteWrapperSuffix(out)
				out.WriteString(" }")
				return true
			}
			out.WriteString("(*__slice")
			WriteBorrowMethod(out, true)
			out.WriteString(").get_or_insert_with(Vec::new)")
			out.WriteString(store)
			out.WriteString("; __slice.clone() }")
			return true
		}

		// append() in Go returns the slice, but our slices are wrapped
		// We need to create the vector on first append so nil slices stay nil
		// until they are actually appended to, then return the wrapped slice.
		if indexExpr, ok := call.Args[0].(*ast.IndexExpr); ok && writeMapIndexSliceAppend(indexExpr) {
			return
		}
		if indexExpr, ok := call.Args[0].(*ast.IndexExpr); ok && writeIndexedSliceAppend(indexExpr) {
			return
		}
		// The target expression is evaluated first, as in Go, then the
		// values, and only then is the target locked.
		out.WriteString("{ let __append_target = ")
		writeAppendTarget(call.Args[0])
		out.WriteString(".clone(); ")
		store := writeAppendedValues()
		if goSliceModeEnabled() {
			// append returns a new header and leaves its operand as it
			// was; the two share the backing array while it has room.
			out.WriteString("let mut __appended")
			if elemRustType, ok := sliceElemPtrSliceCandidateForExpr(call.Args[0]); ok {
				out.WriteString(": Vec<GoPtr<" + elemRustType + ">>")
			} else if typeInfo := GetTypeInfo(); typeInfo != nil {
				if resultType := typeInfo.GetType(call); resultType != nil {
					if _, ok := types.Unalias(resultType).(*types.Slice); ok {
						if rustType := goTypesTypeToRust(resultType); strings.HasPrefix(rustType, "Vec<") {
							out.WriteString(": ")
							out.WriteString(rustType)
						}
					}
				}
			}
			out.WriteString(" = (*__append_target")
			WriteBorrowMethod(out, false)
			out.WriteString(").clone().unwrap_or_default(); __appended")
			out.WriteString(store)
			out.WriteString("; ")
			if call.Ellipsis.IsValid() || len(call.Args) == 1 {
				// append(s, xs...) with no xs, or append(s), returns s:
				// a nil s stays nil (DEV-187).
				out.WriteString("let __append_was_nil = (*__append_target")
				WriteBorrowMethod(out, false)
				out.WriteString(").is_none(); ")
				out.WriteString(GetOuterWrapperType() + "::new(" + GetInnerWrapperType() + "::new(if __append_was_nil && __appended.len() == 0 { None } else { Some(__appended) }))")
				out.WriteString(" }")
				return
			}
			WriteWrapperPrefix(out)
			out.WriteString("__appended")
			WriteWrapperSuffix(out)
			out.WriteString(" }")
			return
		}
		out.WriteString("(*__append_target")
		WriteBorrowMethod(out, true)
		out.WriteString(").get_or_insert_with(Vec::new)")
		out.WriteString(store)
		out.WriteString("; __append_target.clone() }")
	}
}

// appendStoreCopyingElements wraps the call that adds appended values to a
// GoSlice when its elements are structs: a struct's Clone shares its field
// cells, so when the append moves the slice to a new backing array the
// elements it carries over are replaced with Go's copies. Without that the
// old array and the new one share every field, and a write through the old
// slice shows in the new one (DEV-55).
func appendStoreCopyingElements(call *ast.CallExpr, store string) string {
	if !goSliceModeEnabled() {
		return store
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		return store
	}
	sliceType, ok := types.Unalias(typeInfo.GetType(call)).(*types.Slice)
	if !ok {
		if t := typeInfo.GetType(call); t != nil {
			sliceType, ok = t.Underlying().(*types.Slice)
		}
	}
	if ok && isEmptyInterfaceType(sliceType.Elem()) {
		// An interface value has no Clone: a full slice that shares its
		// array copies the elements with go_any_try_clone (#581).
		NeedAnyClone()
		NeedGoSliceAppendInterfaces()
		switch store {
		case ".push(__append_value)":
			return ".push_copying_with(__append_value, |__go_elem| go_any_try_clone(__go_elem.as_ref()))"
		case ".extend(__append_values)":
			return ".extend_copying_with(__append_values, |__go_elem| go_any_try_clone(__go_elem.as_ref()))"
		}
		return store
	}
	if !ok || !typeNeedsGoValueClone(sliceType.Elem()) {
		return store
	}
	NeedGoSliceAppendCopying()
	return ".go_append_copying(|__go_slice| { __go_slice" + store + "; }, |__go_elem| __go_elem" + goStructValueCopyCall + ")"
}

func transpileNamedSliceAppend(out *strings.Builder, call *ast.CallExpr) bool {
	named, sliceType, ok := namedSliceTypeForExpr(call.Args[0])
	if !ok {
		return false
	}
	elemIsPointer := false
	if _, ok := sliceType.Elem().(*types.Pointer); ok {
		elemIsPointer = true
	}
	writeElement := func(expr ast.Expr) {
		if elemIsPointer {
			if ident, ok := expr.(*ast.Ident); ok {
				if isWrappedValueIdent(ident) {
					out.WriteString(RustIdentForUse(ident))
					out.WriteString(".clone()")
					return
				}
				if _, isRangeVar := rangeLoopVars[ident.Name]; isRangeVar {
					out.WriteString(RustIdentForUse(ident))
					out.WriteString(".clone()")
					return
				}
			}
			TranspileExpression(out, expr)
			return
		}
		// A defined []any holds boxed elements, as a []any does (#573).
		if isEmptyInterfaceType(sliceType.Elem()) {
			writeNestedCollectionLiteralElement(out, expr, sliceType.Elem())
			return
		}
		// A named slice of maps holds the maps' handles, as an unnamed one
		// does (#318).
		if writeMapHandleElementValue(out, expr, sliceType.Elem()) {
			return
		}
		if writeNilStdlibInterfaceBareValue(out, expr, sliceType.Elem()) {
			return
		}
		if writeLocalInterfaceSliceElementValue(out, expr, sliceType.Elem()) {
			return
		}
		if named, ok := types.Unalias(sliceType.Elem()).(*types.Named); ok && writeNamedIntegerValueForExpected(out, expr, named) {
			return
		}
		// An element of a defined slice type, append(g, Row{1}, nil, r),
		// is the newtype, as an element of a literal is.
		if _, _, ok := namedSliceTypeFromType(sliceType.Elem()); ok {
			writeArraySliceLiteralElementValue(out, expr, sliceType.Elem())
			return
		}
		// A row of "type rows [][]string" is the row's own slice, not a
		// handle to it, as the literal rows{{"a"}} writes it (#588).
		// Most expressions are written as their value, below: rows[i],
		// grid[i], *p. Those written as a handle have the row read out of
		// it: a variable (or nil, or a range variable's reference), a slice
		// literal, which makes its own cell, and whatever the type checker
		// says yields a handle, as a call's result, a field or s[i:j].
		if _, isSlice := types.Unalias(sliceType.Elem()).(*types.Slice); isSlice {
			switch inner := unwrapParens(expr).(type) {
			case *ast.CompositeLit:
				if !writeBareSliceCompositeLiteral(out, inner, sliceType.Elem()) {
					writeSliceCloneOrEmpty(out, inner)
				}
				return
			case *ast.Ident:
				writeSliceCloneOrEmpty(out, inner)
				return
			default:
				if typeInfo := GetTypeInfo(); typeInfo != nil && expressionReturnsWrappedValueForExtraction(typeInfo, inner) {
					writeSliceCloneOrEmpty(out, inner)
					return
				}
			}
		}
		if !writeOwnedExpressionValue(out, expr) {
			TranspileExpression(out, expr)
		}
	}
	out.WriteString("{ let __base = ")
	writeNamedSliceInnerHandleClone(out, call.Args[0])
	out.WriteString("; let __base_guard = __base")
	WriteBorrowMethod(out, false)
	out.WriteString("; let __base_nil = __base_guard.is_none(); let mut __values = __base_guard.as_ref().cloned().unwrap_or_else(Vec::new); std::mem::drop(__base_guard); ")
	if call.Ellipsis.IsValid() {
		if isNamedSliceExpression(call.Args[1]) {
			out.WriteString("let __src = ")
			writeNamedSliceInnerHandleClone(out, call.Args[1])
			out.WriteString("; let __src_guard = __src")
			WriteBorrowMethod(out, false)
			out.WriteString("; if let Some(__src_values) = __src_guard.as_ref() { __values.extend(__src_values")
			out.WriteString(goElementCopyIter(call.Args[1]))
			out.WriteString("); }; ")
		} else if appendExpandsStringIntoByteSlice(call) {
			// append(w, s...) with a string s appends its bytes.
			out.WriteString("__values.extend(")
			writeOwnedStringStdlibArg(out, call.Args[1])
			out.WriteString(stringBytesMethod(call.Args[1]) + ".iter().cloned()); ")
		} else {
			out.WriteString("__values.extend(")
			if typeInfo := GetTypeInfo(); typeInfo != nil && expressionReturnsWrappedValueForExtraction(typeInfo, call.Args[1]) {
				writeSliceCloneOrEmpty(out, call.Args[1])
			} else {
				TranspileExpression(out, call.Args[1])
			}
			out.WriteString(goElementCopyIter(call.Args[1]))
			out.WriteString("); ")
		}
	} else if len(call.Args) == 2 {
		out.WriteString("__values.push(")
		writeElement(call.Args[1])
		out.WriteString("); ")
	} else {
		out.WriteString("__values.extend(vec![")
		for i := 1; i < len(call.Args); i++ {
			if i > 1 {
				out.WriteString(", ")
			}
			writeElement(call.Args[i])
		}
		out.WriteString("]); ")
	}
	// Appending nothing to a nil slice gives the nil slice back.
	WriteWrapperPrefix(out)
	out.WriteString(goTypesNamedTypeToRust(named))
	out.WriteString("(if __base_nil && __values.is_empty() { ")
	WriteWrappedNone(out)
	out.WriteString(" } else { ")
	WriteWrapperPrefix(out)
	out.WriteString("__values")
	WriteWrapperSuffix(out)
	out.WriteString(" })")
	WriteWrapperSuffix(out)
	out.WriteString(" }")
	return true
}

func transpileLen(out *strings.Builder, call *ast.CallExpr) {
	if len(call.Args) > 0 {
		if writePointedArrayLength(out, call) {
			return
		}
		if lit, ok := call.Args[0].(*ast.BasicLit); ok && lit.Kind == token.STRING {
			out.WriteString(RustStringLiteral(lit.Value))
			out.WriteString(".len()")
			return
		}

		if writeConstStringLen(out, call.Args[0]) {
			return
		}

		typeInfo := GetTypeInfo()
		if typeInfo != nil && typeInfo.IsChannel(call.Args[0]) {
			writeChannelExpression(out, call.Args[0])
			out.WriteString(".len()")
			return
		}

		if typeInfo != nil && goTypeParamHasStringByteSliceConstraint(typeInfo.GetType(call.Args[0])) {
			writeGoByteSequenceLen(out, call.Args[0])
			return
		}

		if writeNamedSliceLen(out, call.Args[0]) {
			return
		}

		if writeNamedMapLen(out, call.Args[0]) {
			return
		}

		if writePointerDerefSliceSize(out, call.Args[0], "len()") {
			return
		}

		if writePointerToArrayLen(out, call.Args[0]) {
			return
		}

		if writeNamedArrayLen(out, call) {
			return
		}

		// len(v.(string)): the assertion gives the String the interface
		// holds, itself, not a cell.
		if assertion, ok := unwrapParens(call.Args[0]).(*ast.TypeAssertExpr); ok && typeInfo != nil && typeInfo.IsString(assertion) {
			out.WriteString("(")
			TranspileExpression(out, assertion)
			out.WriteString(").len()")
			return
		}

		var namedString strings.Builder
		if writeNamedStringNewtypeInnerValue(&namedString, call.Args[0]) {
			out.WriteString("(")
			out.WriteString(namedString.String())
			out.WriteString(").len()")
			return
		}

		// len() returns the length of arrays, slices, maps, strings, or channels.
		// With goroutines, reading the length locks the value; the block
		// ends the lock with the length, so another argument of the same
		// call can lock it again. Without them, the borrow of a slice or
		// map would last as long as the statement: f(s, len(s)) would
		// still be borrowing s while f writes to it.
		_, isSelector := call.Args[0].(*ast.SelectorExpr)
		mutableContainer := typeInfo != nil && (typeInfo.IsSlice(call.Args[0]) || typeInfo.IsMap(call.Args[0])) && !isSelector
		if (NeedsConcurrentWrapper() || mutableContainer) && !isExpressionResultBare(call.Args[0]) {
			out.WriteString("({ let __len = ")
			defer out.WriteString("; __len })")
		}
		if isExpressionResultBare(call.Args[0]) {
			// Bare value (range var, index result, etc.) - access directly
			TranspileExpressionContext(out, call.Args[0], LValue)
			out.WriteString(".len()")
		} else if binary, ok := unwrapParens(call.Args[0]).(*ast.BinaryExpr); ok && binary.Op == token.ADD && typeInfo != nil && typeInfo.IsString(binary) {
			// len(a + b): the concatenation is a String of its own.
			out.WriteString("(")
			TranspileExpression(out, binary)
			out.WriteString(").len()")
		} else if typeInfo != nil && (typeInfo.IsSlice(call.Args[0]) || typeInfo.IsMap(call.Args[0])) {
			if sel, ok := call.Args[0].(*ast.SelectorExpr); ok {
				out.WriteString("({ let __len_target = ")
				writeSelectorHandleClone(out, sel)
				out.WriteString("; let __len_guard = __len_target")
				WriteBorrowMethod(out, false)
				out.WriteString("; __len_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) })")
			} else {
				out.WriteString("(*")
				TranspileExpressionContext(out, call.Args[0], LValue)
				WriteBorrowMethod(out, false)
				out.WriteString(").as_ref().map(|__v| __v.len()).unwrap_or(0)")
			}
		} else {
			// The argument is wrapped, so we need to unwrap it first
			// Keep as usize - Rust's natural size type for collections
			out.WriteString("(*")
			// Use LValue context so identifiers don't unwrap themselves
			TranspileExpressionContext(out, call.Args[0], LValue)
			WriteBorrowMethod(out, false)
			out.WriteString(".as_ref().unwrap()).len()")
		}
	}
}

// writePointedArrayLength writes len(*p) or cap(*p) of an array, named or
// not. When go/types makes the call a constant, it is the array's length:
// Go does not evaluate p, so a nil p does not panic (#546). A p with a call
// or a receive in it, even len(s), is evaluated: its calls are made, an
// index out of range panics, and so does a nil p.
func writeConstantArrayPointerCap(out *strings.Builder, call *ast.CallExpr) bool {
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.info == nil || len(call.Args) != 1 {
		return false
	}
	ptr, ok := types.Unalias(typeInfo.GetType(call.Args[0])).Underlying().(*types.Pointer)
	if !ok {
		return false
	}
	if _, ok := types.Unalias(ptr.Elem()).Underlying().(*types.Array); !ok {
		return false
	}
	tv, ok := typeInfo.info.Types[call]
	if !ok || tv.Value == nil {
		return false
	}
	length, exact := constant.Int64Val(constant.ToInt(tv.Value))
	if !exact {
		return false
	}
	out.WriteString(strconv.FormatInt(length, 10))
	out.WriteString("usize")
	return true
}

func writePointedArrayLength(out *strings.Builder, call *ast.CallExpr) bool {
	if len(call.Args) != 1 {
		return false
	}
	star, ok := unwrapParens(call.Args[0]).(*ast.StarExpr)
	if !ok {
		return false
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.info == nil {
		return false
	}
	tv, ok := typeInfo.info.Types[call]
	if !ok {
		return false
	}
	if tv.Value == nil {
		return writeEvaluatedPointedArrayLength(out, star)
	}
	length, exact := constant.Int64Val(constant.ToInt(tv.Value))
	if !exact {
		return false
	}
	out.WriteString(strconv.FormatInt(length, 10))
	out.WriteString("usize")
	return true
}

// writeEvaluatedPointedArrayLength writes the length of the array *p
// points to, evaluating p and reading its cell, which panics when p is nil.
func writeEvaluatedPointedArrayLength(out *strings.Builder, star *ast.StarExpr) bool {
	typeInfo := GetTypeInfo()
	ptr, ok := types.Unalias(typeInfo.GetType(star.X)).Underlying().(*types.Pointer)
	if !ok {
		return false
	}
	array, ok := types.Unalias(ptr.Elem()).Underlying().(*types.Array)
	if !ok {
		return false
	}
	out.WriteString("{ let __array_ptr = ")
	writePointerHandleExpression(out, star.X)
	out.WriteString("; let __len = (*__array_ptr")
	WriteBorrowMethod(out, false)
	out.WriteString(").as_ref().map(|_| " + strconv.FormatInt(array.Len(), 10) + "usize).unwrap(); __len }")
	return true
}

// writeNamedArrayLen writes len of a value of "type d [3]rune", which is
// its type's length. Only a variable, field or element: anything else may
// have effects to keep.
func writeNamedArrayLen(out *strings.Builder, call *ast.CallExpr) bool {
	// len of an array is a constant, and its operand isn't evaluated, when
	// it has no call or receive: len(v.(grid)) doesn't assert (#566).
	expr := call.Args[0]
	evaluate := false
	switch unwrapParens(expr).(type) {
	case *ast.Ident, *ast.SelectorExpr, *ast.IndexExpr:
	case *ast.TypeAssertExpr:
		// go/types says whether len is a constant, which doesn't
		// evaluate its operand. With a call or a receive in it, it
		// isn't, and f().(grid) runs, and may panic, first.
		if typeInfo := GetTypeInfo(); typeInfo != nil && typeInfo.info != nil {
			tv, ok := typeInfo.info.Types[call]
			evaluate = !ok || tv.Value == nil
		}
	default:
		return false
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		return false
	}
	named, ok := types.Unalias(typeInfo.GetType(expr)).(*types.Named)
	if !ok {
		return false
	}
	array, ok := named.Underlying().(*types.Array)
	if !ok {
		return false
	}
	if evaluate {
		out.WriteString("{ let _ = ")
		TranspileExpression(out, expr)
		out.WriteString("; ")
	}
	out.WriteString(strconv.FormatInt(array.Len(), 10))
	out.WriteString("usize")
	if evaluate {
		out.WriteString(" }")
	}
	return true
}

func writePointerToArrayLen(out *strings.Builder, expr ast.Expr) bool {
	typeInfo := GetTypeInfo()
	if typeInfo == nil || !typeInfo.IsPointerToArray(expr) {
		return false
	}
	arrayType, ok := arrayTypeForExpr(expr, typeInfo)
	if !ok {
		return false
	}
	out.WriteString(strconv.FormatInt(arrayType.Len(), 10))
	return true
}

// writePointerDerefSliceSize writes len(*p) or cap(*p), as member says, for
// p a pointer to a slice: the length or capacity of the slice in p's cell.
// *p is the slice itself, not a handle of one, so cap(*p) borrowed the
// slice as a cell and did not build; log's putBuffer asks cap(*p) of its
// *[]byte.
func writePointerDerefSliceSize(out *strings.Builder, expr ast.Expr, member string) bool {
	star, ok := unwrapParens(expr).(*ast.StarExpr)
	if !ok {
		return false
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		return false
	}
	if _, ok := types.Unalias(typeInfo.GetType(star)).Underlying().(*types.Slice); !ok {
		return false
	}
	operandType := typeInfo.GetType(star.X)
	ptr, ok := types.Unalias(operandType).Underlying().(*types.Pointer)
	if !ok {
		return false
	}
	if _, ok := types.Unalias(ptr.Elem()).Underlying().(*types.Slice); !ok {
		return false
	}
	if ident, ok := unwrapParens(star.X).(*ast.Ident); ok && isSliceElemPtrVar(ident.Name) {
		// line := &lines[i] points at an element of a slice of slices;
		// len(*line) is the length of that element.
		out.WriteString("(")
		writeSliceElemPtrDerefRead(out, ident)
		out.WriteString("." + member + " as i64)")
		return true
	}
	out.WriteString("{ let __slice_holder = ")
	TranspileExpressionContext(out, star.X, LValue)
	out.WriteString(".clone(); let __slice_guard = __slice_holder")
	WriteBorrowMethod(out, false)
	out.WriteString("; __slice_guard.as_ref().map(|__v| __v." + member + ").unwrap_or(0) }")
	return true
}

func writeConstStringLen(out *strings.Builder, expr ast.Expr) bool {
	if _, ok := constStringLiteral(expr); !ok {
		return false
	}
	// A constant of a string type the program defines reads as a value of
	// that type, which has no len; the length is a constant anyway.
	if typeInfo := GetTypeInfo(); typeInfo != nil && anyFormatTypeIsLocalNamedBasic(typeInfo.GetType(expr)) && isNamedStringNewtype(typeInfo.GetType(expr)) {
		if value, ok := constExpressionValue(expr); ok {
			out.WriteString(strconv.Itoa(len(constant.StringVal(value))))
			out.WriteString("usize")
			return true
		}
	}
	TranspileExpression(out, expr)
	out.WriteString(".len()")
	return true
}

func transpileMake(out *strings.Builder, call *ast.CallExpr) {
	if len(call.Args) >= 1 {
		// For named types (type Foo map[K]V), the arg is not a literal type
		// expression. Use go/types to find the underlying type and emit the
		// matching make() shape.
		if _, isChan := call.Args[0].(*ast.ChanType); !isChan {
			if _, isMap := call.Args[0].(*ast.MapType); !isMap {
				if arrayType, isArray := call.Args[0].(*ast.ArrayType); !isArray || arrayType.Len != nil {
					if writeMakeNamedType(out, call) {
						return
					}
				}
			}
		}
		// Check if it's a channel type
		if chanType, ok := call.Args[0].(*ast.ChanType); ok {
			NeedGoChannel()
			elemType := channelElemTypeExprToRust(chanType.Value)
			if len(call.Args) > 1 {
				// Buffered: make(chan T, n)
				out.WriteString("GoChannel::<")
				out.WriteString(elemType)
				out.WriteString(">::new_buffered(")
				writeChannelCapacityAsUsize(out, call.Args[1], elemType)
				out.WriteString(")")
			} else {
				// Unbuffered: make(chan T)
				out.WriteString("GoChannel::<")
				out.WriteString(elemType)
				out.WriteString(">::new()")
			}
			return
		}
		// Check if it's a map type
		if mapType, ok := call.Args[0].(*ast.MapType); ok {
			WriteWrapperPrefix(out)
			TrackImport("BTreeMap")
			keyType := goMapKeyTypeToRustBase(mapType.Key)
			valueType := GoTypeToRust(mapType.Value)
			if typeInfo := GetTypeInfo(); typeInfo != nil {
				if typ := typeInfo.GetType(call.Args[0]); typ != nil {
					if checkedMap, ok := typ.Underlying().(*types.Map); ok {
						keyType = goTypesMapKeyToRust(checkedMap.Key())
						valueType = goTypesMapValueToRust(checkedMap.Elem())
					}
				}
			}
			out.WriteString("BTreeMap::<")
			out.WriteString(keyType)
			out.WriteString(", ")
			out.WriteString(valueType)
			out.WriteString(">::new()")
			out.WriteString(")))")
		} else if arrayType, ok := call.Args[0].(*ast.ArrayType); ok && arrayType.Len == nil {
			// Slice type - check element type
			elementType := zeroValueForGoType(arrayType.Elt)
			elementRustType := goCollectionElemTypeToRust(arrayType.Elt)
			if typeInfo := GetTypeInfo(); typeInfo != nil {
				if typ := typeInfo.GetType(call.Args[0]); typ != nil {
					if sliceType, ok := types.Unalias(typ).Underlying().(*types.Slice); ok {
						elementType = zeroValueForTypesType(sliceType.Elem())
						elementRustType = goTypesCollectionElemTypeToRust(sliceType.Elem())
						if _, isMap := types.Unalias(sliceType.Elem()).(*types.Map); isMap {
							// An element of map type is a handle (#318), and
							// a new one is a nil map.
							var none strings.Builder
							WriteWrappedNone(&none)
							elementType = none.String()
						}
						if isEmptyInterfaceSliceElem(sliceType.Elem()) {
							// A []any element is a Box<dyn Any>, and a new
							// one is a nil interface value (#422).
							var nilAny strings.Builder
							writeNilAnyBox(&nilAny)
							elementType = nilAny.String()
						}
					}
				}
			}
			if ident, ok := arrayType.Elt.(*ast.Ident); ok {
				switch ident.Name {
				case "string":
					elementType = `"".to_string()`
				case "int", "int32", "int64":
					elementType = "0"
				case "float32", "float64":
					elementType = "0.0"
				case "bool":
					elementType = "false"
				}
			}
			if elementType == "Vec::nil()" {
				// make([][]T, n): name the row type, which nothing later
				// may pin down, as when every row is assigned a
				// make([]T, m) of a struct T.
				elementType = "<" + elementRustType + ">::nil()"
			}
			if (elementType == "0" || elementType == "0.0") && rustPrimitiveNumericTypes[elementRustType] {
				// make([]byte, n) is a Vec<u8> even when nothing later pins
				// the element type down, as when the slice only goes to
				// f.Read(buf): an untyped 0 would make it a Vec<i32>.
				elementType += elementRustType
			}

			WriteWrapperPrefix(out)
			if len(call.Args) >= 3 && goSliceModeEnabled() {
				writeGoSliceMakeWithCapacity(out, call.Args, elementType, elementRustType)
			} else if len(call.Args) >= 2 {
				// Check if size is 0
				if lit, ok := call.Args[1].(*ast.BasicLit); ok && lit.Value == "0" {
					// Empty vector with capacity
					out.WriteString("Vec::<")
					out.WriteString(elementRustType)
					out.WriteString(">::with_capacity(")
					if len(call.Args) >= 3 {
						writeExpressionAsUsize(out, call.Args[2])
					} else {
						out.WriteString("0")
					}
					out.WriteString(")")
				} else if len(call.Args) >= 3 {
					// Vector with initial size AND capacity: make([]T, len, cap)
					out.WriteString("{ let mut v = Vec::with_capacity(")
					writeExpressionAsUsize(out, call.Args[2])
					out.WriteString("); v.resize_with(")
					writeExpressionAsUsize(out, call.Args[1])
					out.WriteString(", || ")
					out.WriteString(elementType)
					out.WriteString("); v }")
				} else if makeElementsNeedOwnValues(call.Args[0]) {
					// A struct's Clone shares its field cells, so
					// vec![T::default(); n] would give every element the
					// same fields. Each element is made on its own.
					out.WriteString("(0..")
					writeExpressionAsUsize(out, call.Args[1])
					out.WriteString(").map(|_| ")
					out.WriteString(elementType)
					out.WriteString(").collect::<Vec<")
					out.WriteString(elementRustType)
					out.WriteString(">>()")
				} else {
					// Vector with initial size only
					out.WriteString("vec![")
					out.WriteString(elementType)
					out.WriteString("; ")
					writeExpressionAsUsize(out, call.Args[1])
					out.WriteString("]")
				}
			} else {
				out.WriteString("Vec::new()")
			}
			out.WriteString(")))")
		}
	}
}

var rustPrimitiveNumericTypes = map[string]bool{
	"u8": true, "u16": true, "u32": true, "u64": true, "usize": true,
	"i8": true, "i16": true, "i32": true, "i64": true, "isize": true,
	"f32": true, "f64": true,
}

// writeMakeNamedType handles make(T) where T is a named type whose underlying
// type is map/slice/chan. Returns true if it emitted output. When the type is
// a *types.Named (defined type with potential methods, not an alias), the
// inner collection constructor is wrapped in the named tuple struct so the
// resulting value carries the named type identity. Aliases collapse via
// types.Unalias and emit the underlying form only.
func writeMakeNamedType(out *strings.Builder, call *ast.CallExpr) bool {
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		return false
	}
	typ := typeInfo.GetType(call.Args[0])
	if typ == nil {
		return false
	}
	unaliased := types.Unalias(typ)
	var namedName string
	if named, ok := unaliased.(*types.Named); ok && named.Obj() != nil {
		namedName = goTypesNamedTypeToRust(named)
	}
	if elemType, ok := goTypeParamSliceConstraintElem(unaliased); ok {
		WriteWrapperPrefix(out)
		writeSliceMakeBody(out, call.Args, sliceMakeElementZero(elemType), goTypesCollectionElemTypeToRust(elemType))
		WriteWrapperSuffix(out)
		return true
	}
	switch ut := unaliased.Underlying().(type) {
	case *types.Map:
		WriteWrapperPrefix(out)
		if namedName != "" {
			out.WriteString(namedName)
			out.WriteString("(")
			WriteWrapperPrefix(out)
		}
		TrackImport("BTreeMap")
		out.WriteString("BTreeMap::<")
		out.WriteString(goTypesMapKeyToRust(ut.Key()))
		out.WriteString(", ")
		out.WriteString(goTypesMapValueToRust(ut.Elem()))
		out.WriteString(">::new()")
		if namedName != "" {
			WriteWrapperSuffix(out)
			out.WriteString(")")
		}
		WriteWrapperSuffix(out)
		return true
	case *types.Slice:
		elementType := sliceMakeElementZero(ut.Elem())
		WriteWrapperPrefix(out)
		if namedName != "" {
			out.WriteString(namedName)
			out.WriteString("(")
			WriteWrapperPrefix(out)
		}
		writeSliceMakeBody(out, call.Args, elementType, goTypesCollectionElemTypeToRust(ut.Elem()))
		if namedName != "" {
			WriteWrapperSuffix(out)
			out.WriteString(")")
		}
		WriteWrapperSuffix(out)
		return true
	case *types.Chan:
		NeedGoChannel()
		elemType := goTypesChannelElemTypeToRust(ut.Elem())
		out.WriteString("GoChannel::<")
		out.WriteString(elemType)
		if len(call.Args) > 1 {
			out.WriteString(">::new_buffered(")
			writeChannelCapacityAsUsize(out, call.Args[1], elemType)
			out.WriteString(")")
		} else {
			out.WriteString(">::new()")
		}
		return true
	}
	return false
}

// sliceMakeElementZero is the value make gives each element of a slice of
// elemType: an element of map type is a handle (#318), and a new one is a
// nil map, as in the literal []map case.
func sliceMakeElementZero(elemType types.Type) string {
	if isUnnamedMapType(elemType) {
		var none strings.Builder
		WriteWrappedNone(&none)
		return none.String()
	}
	return zeroValueForTypesType(elemType)
}

// writeSliceMakeBody emits the inner Vec expression for make([]T, ...) variants.
// Caller wraps with WriteWrapperPrefix/Suffix.
func writeSliceMakeBody(out *strings.Builder, args []ast.Expr, elementType string, elementRustType string) {
	if len(args) < 2 {
		out.WriteString("Vec::new()")
		return
	}
	if len(args) >= 3 && goSliceModeEnabled() {
		writeGoSliceMakeWithCapacity(out, args, elementType, elementRustType)
		return
	}
	if lit, ok := args[1].(*ast.BasicLit); ok && lit.Value == "0" {
		out.WriteString("Vec::<")
		out.WriteString(elementRustType)
		out.WriteString(">::with_capacity(")
		if len(args) >= 3 {
			writeExpressionAsUsize(out, args[2])
		} else {
			out.WriteString("0")
		}
		out.WriteString(")")
		return
	}
	if len(args) >= 3 {
		out.WriteString("{ let mut v = Vec::with_capacity(")
		writeExpressionAsUsize(out, args[2])
		out.WriteString("); v.resize(")
		writeExpressionAsUsize(out, args[1])
		out.WriteString(", ")
		out.WriteString(elementType)
		out.WriteString("); v }")
		return
	}
	out.WriteString("vec![")
	out.WriteString(elementType)
	out.WriteString("; ")
	writeExpressionAsUsize(out, args[1])
	out.WriteString("]")
}

// writeChannelCapacityAsUsize writes the capacity of make(chan T, n) for a
// channel of elemType values. A capacity that is negative, or that is too
// large for the channel's buffer to be allocated, panics as Go's makechan
// does; a constant one Go has checked already.
func writeChannelCapacityAsUsize(out *strings.Builder, expr ast.Expr, elemType string) {
	if lit, ok := expr.(*ast.BasicLit); ok && lit.Kind == token.INT {
		out.WriteString(RustIntegerLiteral(lit.Value))
		out.WriteString(" as usize")
		return
	}
	if typeInfo := GetTypeInfo(); typeInfo != nil {
		if tv, ok := typeInfo.info.Types[expr]; ok && tv.Value != nil {
			writeExpressionAsUsize(out, expr)
			return
		}
	}
	out.WriteString("{ let __cap = (")
	writeExpressionAsUsize(out, expr)
	out.WriteString(") as isize; if __cap < 0 || (__cap as u128) * (std::mem::size_of::<")
	out.WriteString(elemType)
	out.WriteString(">().max(1) as u128) > (1u128 << 48) { panic!(\"makechan: size out of range\") } __cap as usize }")
}

func transpileCap(out *strings.Builder, call *ast.CallExpr) {
	if len(call.Args) > 0 {
		if writePointedArrayLength(out, call) {
			return
		}
		// cap(p) of a pointer to an array is the array's length, a
		// constant go/types folds, nil pointer or not.
		if writeConstantArrayPointerCap(out, call) {
			return
		}
		typeInfo := GetTypeInfo()
		if typeInfo != nil && typeInfo.IsChannel(call.Args[0]) {
			writeChannelExpression(out, call.Args[0])
			out.WriteString(".capacity()")
			return
		}

		if writeNamedSliceCap(out, call.Args[0]) {
			return
		}

		if writePointerDerefSliceSize(out, call.Args[0], "capacity()") {
			return
		}

		member := "capacity()"
		if typeInfo != nil && typeInfo.IsArray(call.Args[0]) {
			member = "len()"
		}

		if isExpressionResultBare(call.Args[0]) {
			TranspileExpressionContext(out, call.Args[0], LValue)
			out.WriteString(".")
			out.WriteString(member)
		} else if typeInfo != nil && typeInfo.IsSlice(call.Args[0]) {
			if sel, ok := call.Args[0].(*ast.SelectorExpr); ok {
				out.WriteString("({ let __cap_target = ")
				writeSelectorHandleClone(out, sel)
				out.WriteString("; let __cap_guard = __cap_target")
				WriteBorrowMethod(out, false)
				out.WriteString("; __cap_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0) })")
			} else {
				out.WriteString("(*")
				TranspileExpressionContext(out, call.Args[0], LValue)
				WriteBorrowMethod(out, false)
				out.WriteString(").as_ref().map(|__v| __v.capacity()).unwrap_or(0)")
			}
		} else {
			out.WriteString("(*")
			TranspileExpressionContext(out, call.Args[0], LValue)
			WriteBorrowMethod(out, false)
			out.WriteString(".as_ref().unwrap()).")
			out.WriteString(member)
		}
	}
}

func transpileDelete(out *strings.Builder, call *ast.CallExpr) {
	if len(call.Args) >= 2 {
		var keyType types.Type
		if typeInfo := GetTypeInfo(); typeInfo != nil {
			keyType, _ = typeInfo.GetMapTypes(call.Args[0])
		}
		out.WriteString("{ let __map_handle = ")
		if isNamedMapExpression(call.Args[0]) {
			writeNamedMapInnerHandleClone(out, call.Args[0])
		} else {
			TranspileExpressionContext(out, call.Args[0], LValue)
			out.WriteString(".clone()")
		}
		// delete on a nil map does nothing, as in Go, though the key is
		// still evaluated, before the map is borrowed.
		out.WriteString("; let __delete_key = ")
		seed := currentLineText(out)
		var key strings.Builder
		key.WriteString(seed)
		writeMapLookupKeyWithType(&key, call.Args[1], keyType)
		keyText := key.String()[len(seed):]
		removeKey := "__delete_key"
		if rustTextTakesGuard(keyText) && strings.HasPrefix(keyText, "&") && strings.HasSuffix(keyText, ".as_ref().unwrap())") {
			// A key read in place out of a cell, &(*k.borrow()...) for k
			// in "for k = range m", is a reference into the cell's guard,
			// which ends with the let: the delete keeps a copy of the key
			// instead.
			out.WriteString("(")
			out.WriteString(keyText)
			out.WriteString(").to_owned()")
			removeKey = "&__delete_key"
		} else {
			out.WriteString(keyText)
		}
		out.WriteString("; let mut __map_guard = __map_handle")
		WriteBorrowMethod(out, true)
		out.WriteString("; if let Some(__map) = __map_guard.as_mut() { __map.remove(" + removeKey + "); } }")
	}
}

func transpileClear(out *strings.Builder, call *ast.CallExpr) {
	if len(call.Args) == 0 {
		return
	}
	arg := call.Args[0]
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		out.WriteString("unimplemented!(\"type info required for clear\")")
		return
	}
	argType := typeInfo.GetType(arg)
	if argType == nil {
		out.WriteString("unimplemented!(\"type info required for clear\")")
		return
	}
	switch typ := coreUnderlyingType(argType).(type) {
	case *types.Map:
		writeClearMap(out, arg)
	case *types.Slice:
		writeClearSlice(out, arg, typ.Elem())
	default:
		out.WriteString("unimplemented!(\"clear requires map or slice type\")")
	}
}

func writeClearMap(out *strings.Builder, arg ast.Expr) {
	out.WriteString("{ let __clear_holder = ")
	if isNamedMapExpression(arg) {
		writeNamedMapInnerHandleClone(out, arg)
	} else {
		TranspileExpressionContext(out, arg, LValue)
		out.WriteString(".clone()")
	}
	out.WriteString("; let mut __clear_guard = __clear_holder")
	WriteBorrowMethod(out, true)
	out.WriteString("; if let Some(__clear_map) = __clear_guard.as_mut() { __clear_map.clear(); } }")
}

func writeClearSlice(out *strings.Builder, arg ast.Expr, elemType types.Type) {
	// An element of map type is a handle, cleared to a nil map (#318).
	zeroValue := collectionElementZeroValue(elemType)
	if slice, ok := unwrapParens(arg).(*ast.SliceExpr); ok {
		writeClearSliceExpr(out, slice, zeroValue)
		return
	}
	out.WriteString("{ let __clear_holder = ")
	writeClearSliceHandle(out, arg)
	out.WriteString("; let mut __clear_guard = __clear_holder")
	WriteBorrowMethod(out, true)
	out.WriteString("; if let Some(__clear_seq) = __clear_guard.as_mut() { for __clear_elem in __clear_seq.iter_mut() { *__clear_elem = ")
	out.WriteString(zeroValue)
	out.WriteString("; } } }")
}

func writeClearSliceExpr(out *strings.Builder, slice *ast.SliceExpr, zeroValue string) {
	out.WriteString("{ let __clear_start = ")
	if slice.Low != nil {
		writeExpressionAsUsize(out, slice.Low)
	} else {
		out.WriteString("0usize")
	}
	out.WriteString("; let __clear_end = ")
	if slice.High != nil {
		writeExpressionAsUsize(out, slice.High)
	} else {
		writeClearSliceLen(out, slice.X)
	}
	out.WriteString("; let __clear_holder = ")
	writeClearSliceHandle(out, slice.X)
	out.WriteString("; let mut __clear_guard = __clear_holder")
	WriteBorrowMethod(out, true)
	// a[lo:hi] of an array clears the array's own elements, as
	// compress/flate's clear(d.hashHead[:]) does.
	if goSliceModeEnabled() && !sliceExprSubjectIsArray(slice) {
		// s[lo:hi] reaches up to cap(s), as in Delete's clear(s[len(s):oldlen]);
		// the window shares s's backing array.
		out.WriteString("; if let Some(__clear_seq) = __clear_guard.as_mut() { let __clear_cap = __clear_seq.capacity(); let mut __clear_window = __clear_seq.reslice3_zeroed(__clear_start, __clear_end, __clear_cap); for __clear_elem in __clear_window.as_mut_slice().iter_mut() { *__clear_elem = ")
		out.WriteString(zeroValue)
		out.WriteString("; } } }")
		return
	}
	out.WriteString("; if let Some(__clear_seq) = __clear_guard.as_mut() { assert!(__clear_start <= __clear_end && __clear_end <= __clear_seq.len()); for __clear_i in __clear_start..__clear_end { __clear_seq[__clear_i] = ")
	out.WriteString(zeroValue)
	out.WriteString("; } } }")
}

// sliceExprSubjectIsArray reports whether slice slices an array, or the
// array a pointer points at.
func sliceExprSubjectIsArray(slice *ast.SliceExpr) bool {
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		return false
	}
	t := typeInfo.GetType(slice.X)
	if t == nil {
		return false
	}
	t = t.Underlying()
	if ptr, ok := t.(*types.Pointer); ok {
		t = ptr.Elem().Underlying()
	}
	_, ok := t.(*types.Array)
	return ok
}

func writeClearSliceHandle(out *strings.Builder, expr ast.Expr) {
	if isNamedSliceExpression(expr) {
		writeNamedSliceInnerHandleClone(out, expr)
		return
	}
	TranspileExpressionContext(out, expr, LValue)
	out.WriteString(".clone()")
}

func writeClearSliceLen(out *strings.Builder, expr ast.Expr) {
	if isNamedSliceExpression(expr) {
		writeNamedSliceLen(out, expr)
		return
	}
	out.WriteString("{ let __clear_len_holder = ")
	TranspileExpressionContext(out, expr, LValue)
	out.WriteString(".clone(); let __clear_len_guard = __clear_len_holder")
	WriteBorrowMethod(out, false)
	out.WriteString("; __clear_len_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }")
}

func transpileCopy(out *strings.Builder, call *ast.CallExpr) {
	if len(call.Args) >= 2 {
		// Go: copy(dst, src) copies min(len(dst), len(src)) elements, returns count
		typeInfo := GetTypeInfo()
		srcIsString := typeInfo != nil && typeInfo.IsString(call.Args[1])

		if dstSlice, ok := call.Args[0].(*ast.SliceExpr); ok && writeCopyNamedSliceDestinationSlice(out, dstSlice, call.Args[1], srcIsString) {
			return
		}

		if isNamedSliceExpression(call.Args[0]) {
			indent, innerIndent := startCopyBlock(out)
			out.WriteString(innerIndent)
			out.WriteString("let _dst_holder = ")
			writeNamedSliceInnerHandleClone(out, call.Args[0])
			out.WriteString(";\n")
			out.WriteString(innerIndent)
			out.WriteString("let _src = ")
			writeCopySourceValue(out, call.Args[1], srcIsString)
			out.WriteString(";\n")
			out.WriteString(innerIndent)
			out.WriteString("let _dst_len = { let _dst_guard = _dst_holder")
			WriteBorrowMethod(out, false)
			out.WriteString("; _dst_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) };\n")
			writeCopyCountLine(out, innerIndent, "_dst_len")
			writeCopyLoop(out, innerIndent, copySourceElementCopy(call.Args[1], srcIsString), func() {
				out.WriteString("(*_dst_holder")
				WriteBorrowMethod(out, true)
				out.WriteString(".as_mut().unwrap())[_i]")
			})
			finishCopyBlock(out, indent, innerIndent)
			return
		}

		if dstSlice, ok := call.Args[0].(*ast.SliceExpr); ok && writeCopyDefinedArrayDestination(out, dstSlice, call.Args[1], srcIsString) {
			return
		}

		if dstSlice, ok := call.Args[0].(*ast.SliceExpr); ok {
			indent, innerIndent := startCopyBlock(out)
			out.WriteString(innerIndent)
			out.WriteString("let _dst_start = ")
			writeCopySliceLow(out, dstSlice)
			out.WriteString(";\n")
			out.WriteString(innerIndent)
			out.WriteString("let _dst_len = ")
			writeCopySliceLen(out, dstSlice)
			out.WriteString(";\n")
			out.WriteString(innerIndent)
			out.WriteString("let _src = ")
			writeCopySourceValue(out, call.Args[1], srcIsString)
			out.WriteString(";\n")
			writeCopyCountLine(out, innerIndent, "_dst_len")
			writeCopyLoop(out, innerIndent, copySourceElementCopy(call.Args[1], srcIsString), func() {
				// copy(grid[i][:n], ...) writes into the row grid[i], an
				// array held in grid's own cell, not into a copy of it.
				if row, ok := copyDestinationArrayRow(dstSlice); ok {
					out.WriteString("(*")
					TranspileExpressionContext(out, row.X, LValue)
					WriteBorrowMethod(out, true)
					out.WriteString(".as_mut().unwrap())[")
					writeExpressionAsUsize(out, row.Index)
					out.WriteString("][_dst_start + _i]")
					return
				}
				out.WriteString("(*")
				TranspileExpressionContext(out, dstSlice.X, LValue)
				WriteBorrowMethod(out, true)
				out.WriteString(".as_mut().unwrap())[_dst_start + _i]")
			})
			finishCopyBlock(out, indent, innerIndent)
			return
		}

		if copyDestinationIsBareSlice(call.Args[0]) {
			indent, innerIndent := startCopyBlock(out)
			out.WriteString(innerIndent)
			out.WriteString("let mut _dst = ")
			if ident, ok := bareSliceRangeValue(call.Args[0]); ok {
				// row in "for _, row := range grid" refers to the
				// element's header; a copy of the header shares its
				// elements, so the writes reach grid's row.
				out.WriteString(rustIdentForUseWithCapture(ident))
				out.WriteString(".clone()")
			} else {
				TranspileExpression(out, call.Args[0])
			}
			out.WriteString(";\n")
			out.WriteString(innerIndent)
			out.WriteString("let _src = ")
			writeCopySourceValue(out, call.Args[1], srcIsString)
			out.WriteString(";\n")
			writeCopyCountLine(out, innerIndent, "_dst.len()")
			writeCopyLoop(out, innerIndent, copySourceElementCopy(call.Args[1], srcIsString), func() {
				out.WriteString("_dst[_i]")
			})
			finishCopyBlock(out, indent, innerIndent)
			return
		}

		indent, innerIndent := startCopyBlock(out)
		out.WriteString(innerIndent)
		out.WriteString("let _src = ")
		writeCopySourceValue(out, call.Args[1], srcIsString)
		out.WriteString(";\n")
		out.WriteString(innerIndent)
		out.WriteString("let _n = std::cmp::min(")
		writeCopyDestination(out, call.Args[0], false)
		out.WriteString(".len(), _src.len());\n")
		// Destination needs mutable borrow for assignment.
		writeCopyLoop(out, innerIndent, copySourceElementCopy(call.Args[1], srcIsString), func() {
			writeCopyDestination(out, call.Args[0], true)
			out.WriteString("[_i]")
		})
		finishCopyBlock(out, indent, innerIndent)
	}
}

// copyDestinationArrayRow returns grid[i] of a copy destination grid[i][lo:hi]
// whose row is an array held bare in grid, an array or slice in a cell of
// its own: compress/flate's copy(leafCounts[level][:level], ...).
func copyDestinationArrayRow(dst *ast.SliceExpr) (*ast.IndexExpr, bool) {
	row, ok := unwrapParens(dst.X).(*ast.IndexExpr)
	if !ok {
		return nil, false
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		return nil, false
	}
	rowType := typeInfo.GetType(row)
	if rowType == nil {
		return nil, false
	}
	if _, ok := types.Unalias(rowType).(*types.Array); !ok {
		return nil, false
	}
	switch unwrapParens(row.X).(type) {
	case *ast.Ident, *ast.SelectorExpr:
	default:
		return nil, false
	}
	if isExpressionResultBare(row.X) {
		return nil, false
	}
	holderType := typeInfo.GetType(row.X)
	if holderType == nil {
		return nil, false
	}
	switch types.Unalias(holderType).(type) {
	case *types.Array, *types.Slice:
		return row, true
	}
	return nil, false
}

func writeCopyNamedSliceDestinationSlice(out *strings.Builder, dstSlice *ast.SliceExpr, src ast.Expr, srcIsString bool) bool {
	sliceSubject := unwrapParens(dstSlice.X)
	if !isNamedSliceExpression(sliceSubject) {
		return false
	}
	indent, innerIndent := startCopyBlock(out)
	out.WriteString(innerIndent)
	out.WriteString("let _dst_holder = ")
	writeNamedSliceInnerHandleClone(out, sliceSubject)
	out.WriteString(";\n")
	out.WriteString(innerIndent)
	out.WriteString("let _dst_start = ")
	writeCopySliceLow(out, dstSlice)
	out.WriteString(";\n")
	out.WriteString(innerIndent)
	out.WriteString("let _dst_len = ")
	if dstSlice.High != nil {
		out.WriteString("(")
		writeExpressionAsUsize(out, dstSlice.High)
		out.WriteString(") - _dst_start")
	} else {
		out.WriteString("{ let _dst_guard = _dst_holder")
		WriteBorrowMethod(out, false)
		out.WriteString("; _dst_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) } - _dst_start")
	}
	out.WriteString(";\n")
	out.WriteString(innerIndent)
	out.WriteString("let _src = ")
	writeCopySourceValue(out, src, srcIsString)
	out.WriteString(";\n")
	writeCopyCountLine(out, innerIndent, "_dst_len")
	writeCopyLoop(out, innerIndent, copySourceElementCopy(src, srcIsString), func() {
		out.WriteString("(*_dst_holder")
		WriteBorrowMethod(out, true)
		out.WriteString(".as_mut().unwrap())[_dst_start + _i]")
	})
	finishCopyBlock(out, indent, innerIndent)
	return true
}

// writeCopyDefinedArrayDestination writes copy(h[lo:hi], src) for h of a
// defined array type, type Hash [32]byte, into the cell of the array the
// newtype holds, and reports whether dst is one.
func writeCopyDefinedArrayDestination(out *strings.Builder, dst *ast.SliceExpr, src ast.Expr, srcIsString bool) bool {
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		return false
	}
	subject := dst.X
	if star, ok := unwrapParens(subject).(*ast.StarExpr); ok {
		subject = star.X
	}
	_, array, ok := definedArrayNewtype(typeInfo.GetType(subject))
	if !ok {
		return false
	}
	var cell strings.Builder
	if !writeDefinedArrayCellHandle(&cell, dst.X) {
		return false
	}
	indent, innerIndent := startCopyBlock(out)
	out.WriteString(innerIndent)
	out.WriteString("let _dst_start = ")
	writeCopySliceLow(out, dst)
	out.WriteString(";\n")
	out.WriteString(innerIndent)
	out.WriteString("let _dst_cell = ")
	out.WriteString(cell.String())
	out.WriteString(";\n")
	out.WriteString(innerIndent)
	out.WriteString("let _dst_len = ")
	if dst.High != nil {
		out.WriteString("(")
		writeExpressionAsUsize(out, dst.High)
		out.WriteString(") - _dst_start;\n")
	} else {
		out.WriteString("(" + strconv.FormatInt(array.Len(), 10) + "usize) - _dst_start;\n")
	}
	out.WriteString(innerIndent)
	out.WriteString("let _src = ")
	writeCopySourceValue(out, src, srcIsString)
	out.WriteString(";\n")
	writeCopyCountLine(out, innerIndent, "_dst_len")
	writeCopyLoop(out, innerIndent, copySourceElementCopy(src, srcIsString), func() {
		out.WriteString("(*_dst_cell")
		WriteBorrowMethod(out, true)
		out.WriteString(".as_mut().unwrap())[_dst_start + _i]")
	})
	finishCopyBlock(out, indent, innerIndent)
	return true
}

func startCopyBlock(out *strings.Builder) (string, string) {
	indent := currentLineIndent(out)
	out.WriteString("{\n")
	return indent, indent + "    "
}

func writeCopyCountLine(out *strings.Builder, innerIndent string, dstLen string) {
	out.WriteString(innerIndent)
	out.WriteString("let _n = std::cmp::min(")
	out.WriteString(dstLen)
	out.WriteString(", _src.len());\n")
}

// copySourceElementCopy returns what follows "_src[_i]" to give the
// destination of copy(dst, src) its own copy of one element, or "" when the
// type checker has no type for src. The bytes of a string source are plain
// values.
func copySourceElementCopy(src ast.Expr, srcIsString bool) string {
	if srcIsString {
		return ".clone()"
	}
	if copySourceIsAnySlice(src) {
		// A Box<dyn Any> has no Clone: each element is a box of its own
		// holding a copy of the value (#426).
		NeedAnyClone()
		return "go_any_clone({}.as_ref())"
	}
	copyCall, known := elementGoValueCopyCall(src)
	if !known {
		return ""
	}
	return copyCall
}

func writeCopyLoop(out *strings.Builder, innerIndent string, elementCopy string, writeDestination func()) {
	out.WriteString(innerIndent)
	out.WriteString("for _i in 0.._n {\n")
	out.WriteString(innerIndent)
	out.WriteString("    ")
	writeDestination()
	if elementCopy == "" {
		out.WriteString(" = ")
		out.WriteString(goValueCopyNeedsTypeInfo)
	} else if strings.Contains(elementCopy, "{}") {
		out.WriteString(" = ")
		out.WriteString(strings.Replace(elementCopy, "{}", "_src[_i]", 1))
	} else {
		out.WriteString(" = _src[_i]")
		out.WriteString(elementCopy)
	}
	out.WriteString(";\n")
	out.WriteString(innerIndent)
	out.WriteString("}\n")
}

func finishCopyBlock(out *strings.Builder, indent, innerIndent string) {
	out.WriteString(innerIndent)
	WriteWrapperPrefix(out)
	out.WriteString("_n as " + rustIntType())
	WriteWrapperSuffix(out)
	out.WriteString("\n")
	out.WriteString(indent)
	out.WriteString("}")
}

func copyDestinationIsBareSlice(dst ast.Expr) bool {
	typeInfo := GetTypeInfo()
	if typeInfo == nil || !typeInfo.IsSlice(dst) {
		return false
	}
	if isExpressionResultBare(dst) {
		return true
	}
	_, ok := unwrapParens(dst).(*ast.TypeAssertExpr)
	return ok
}

// writeCopyDestination emits the unwrapped slice place for a copy() destination
// that is not itself a slice expression (a bare variable or a struct field). The
// destination of copy() is a wrapped slice handle in our model, so both the
// length term and the per-element assignment must reach through the wrapper to
// the inner Vec. Using TranspileExpressionContext(LValue) yields the handle
// without cloning, so the mutable borrow writes into the live slice rather than
// a discarded temporary (the prior else-branch cloned field selectors, silently
// dropping the copy).
func writeCopyDestination(out *strings.Builder, dst ast.Expr, mutable bool) {
	typeInfo := GetTypeInfo()
	if typeInfo != nil && typeInfo.IsSlice(dst) && !isExpressionResultBare(dst) {
		out.WriteString("(*")
		TranspileExpressionContext(out, dst, LValue)
		WriteBorrowMethod(out, mutable)
		if mutable {
			out.WriteString(".as_mut().unwrap())")
		} else {
			out.WriteString(".as_ref().unwrap())")
		}
		return
	}
	out.WriteString("(")
	TranspileExpression(out, dst)
	out.WriteString(")")
}

func writeCopySourceValue(out *strings.Builder, expr ast.Expr, isString bool) {
	if isString {
		writeStringSequenceValue(out, expr)
		out.WriteString(stringBytesMethod(expr) + ".to_vec()")
		return
	}
	if copySourceIsAnySlice(expr) && !isNamedSliceExpression(unwrapParens(expr)) {
		// The values are copied first, as memmove does, each a box of its
		// own: a Box<dyn Any> has no Clone for to_vec to use (#426).
		NeedAnyClone()
		snapshot := ".iter().map(|__e| go_any_clone(__e.as_ref())).collect::<std::vec::Vec<_>>()"
		if _, isSliceExpr := unwrapParens(expr).(*ast.SliceExpr); isSliceExpr {
			out.WriteString("(*")
			TranspileExpression(out, expr)
			WriteBorrowMethod(out, false)
			out.WriteString(".as_ref().unwrap())")
			out.WriteString(snapshot)
			return
		}
		out.WriteString("{ let __copy_src_holder = ")
		TranspileExpressionContext(out, expr, LValue)
		out.WriteString(".clone(); let __copy_src_guard = __copy_src_holder")
		WriteBorrowMethod(out, false)
		out.WriteString("; __copy_src_guard.as_ref().map(|__s| __s" + snapshot + ").unwrap_or_default() }")
		return
	}
	if writeNamedSliceCopySourceValue(out, expr) {
		return
	}
	if typeInfo := GetTypeInfo(); typeInfo != nil && typeInfo.IsSlice(expr) && !isExpressionResultBare(expr) {
		// A GoSlice clone shares its backing array, which copy(s[i+1:], s[i:])
		// writes while it reads: take the values first, as memmove does.
		snapshot := ".clone()"
		if goSliceModeEnabled() {
			snapshot = ".to_vec()"
		}
		if _, isSliceExpr := unwrapParens(expr).(*ast.SliceExpr); isSliceExpr {
			out.WriteString("(*")
			TranspileExpression(out, expr)
			WriteBorrowMethod(out, false)
			out.WriteString(".as_ref().unwrap())")
			out.WriteString(snapshot)
			return
		}
		out.WriteString("{ let __copy_src_holder = ")
		TranspileExpressionContext(out, expr, LValue)
		out.WriteString(".clone(); let __copy_src_guard = __copy_src_holder")
		WriteBorrowMethod(out, false)
		if goSliceModeEnabled() {
			out.WriteString("; __copy_src_guard.as_ref().map(|__s| __s.to_vec()).unwrap_or_default() }")
		} else {
			out.WriteString("; __copy_src_guard.as_ref().cloned().unwrap_or_default() }")
		}
		return
	}
	out.WriteString("(")
	TranspileExpression(out, expr)
	out.WriteString(").clone()")
}

// copySourceIsAnySlice reports whether src, copy's source, is a slice of
// empty interface values, []any or []interface{}.
func copySourceIsAnySlice(src ast.Expr) bool {
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		return false
	}
	slice, ok := types.Unalias(typeInfo.GetType(src)).(*types.Slice)
	return ok && isEmptyInterfaceType(slice.Elem())
}

func writeNamedSliceCopySourceValue(out *strings.Builder, expr ast.Expr) bool {
	expr = unwrapParens(expr)
	if slice, ok := expr.(*ast.SliceExpr); ok {
		sliceSubject := unwrapParens(slice.X)
		if isNamedSliceExpression(sliceSubject) {
			out.WriteString("{ let __slice_holder = ")
			writeNamedSliceInnerHandleClone(out, sliceSubject)
			out.WriteString("; let __slice_guard = __slice_holder")
			WriteBorrowMethod(out, false)
			out.WriteString("; let __seq = __slice_guard.as_ref().cloned().unwrap_or_default(); __seq[")
			if slice.Low != nil {
				writeExpressionAsUsize(out, slice.Low)
			}
			out.WriteString("..")
			if slice.High != nil {
				writeExpressionAsUsize(out, slice.High)
			}
			out.WriteString("].to_vec() }")
			return true
		}
		if isNamedArrayExpression(sliceSubject) {
			out.WriteString("{ let __array_holder = ")
			writeNamedArrayInnerHandleClone(out, sliceSubject)
			out.WriteString("; let __array_guard = __array_holder")
			WriteBorrowMethod(out, false)
			out.WriteString("; let __seq = __array_guard.as_ref().unwrap(); __seq[")
			if slice.Low != nil {
				writeExpressionAsUsize(out, slice.Low)
			}
			out.WriteString("..")
			if slice.High != nil {
				writeExpressionAsUsize(out, slice.High)
			}
			out.WriteString("].to_vec() }")
			return true
		}
		return false
	}
	if !isNamedSliceExpression(expr) {
		return false
	}
	out.WriteString("{ let __slice_holder = ")
	writeNamedSliceInnerHandleClone(out, expr)
	out.WriteString("; let __slice_guard = __slice_holder")
	WriteBorrowMethod(out, false)
	out.WriteString("; __slice_guard.as_ref().cloned().unwrap_or_default() }")
	return true
}

func writeCopySliceLow(out *strings.Builder, slice *ast.SliceExpr) {
	if slice.Low != nil {
		writeExpressionAsUsize(out, slice.Low)
	} else {
		out.WriteString("0")
	}
}

func writeCopySliceLen(out *strings.Builder, slice *ast.SliceExpr) {
	if slice.High != nil {
		out.WriteString("(")
		writeExpressionAsUsize(out, slice.High)
		out.WriteString(") - _dst_start")
	} else if row, ok := copyDestinationArrayRow(slice); ok {
		// The row of grid[i][lo:] is an array, whose length is its type's.
		array := types.Unalias(GetTypeInfo().GetType(row)).(*types.Array)
		out.WriteString("(" + strconv.FormatInt(array.Len(), 10) + "usize) - _dst_start")
	} else {
		out.WriteString("(*")
		TranspileExpressionContext(out, slice.X, LValue)
		WriteBorrowMethod(out, false)
		out.WriteString(".as_ref().unwrap()).len() - _dst_start")
	}
}

func transpileNew(out *strings.Builder, call *ast.CallExpr) {
	if len(call.Args) > 0 {
		if elem, ok := newCallValueType(call); ok {
			writeFunctionSignatureCallArgument(out, call.Args[0], elem)
			return
		}
		if newCallAllocatesFunctionSlot(call) {
			WriteWrappedNone(out)
			return
		}
		if typeInfo := GetTypeInfo(); typeInfo != nil {
			if _, ok := bareSyncPointerHelper(typeInfo.GetType(call)); ok {
				// new(sync.Mutex) is a new helper, which is the pointer.
				out.WriteString(goTypeToRustBase(call.Args[0]))
				out.WriteString("::new()")
				return
			}
		}
		WriteWrapperPrefix(out)
		if typ, ok := newCallUnnamedArrayType(call); ok {
			// [T; N] has no path for ::default(), and no Default past 32.
			out.WriteString(zeroValueForTypesType(typ))
		} else {
			out.WriteString(rustDefaultConstructorExpression(goTypeToRustBase(call.Args[0])))
		}
		out.WriteString(")))")
	}
}

func newCallValueType(call *ast.CallExpr) (types.Type, bool) {
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.info == nil || typeInfo.info.Types[call.Args[0]].IsType() {
		return nil, false
	}
	ptr, ok := types.Unalias(typeInfo.GetType(call)).(*types.Pointer)
	if !ok {
		return nil, false
	}
	return ptr.Elem(), true
}

// newCallUnnamedArrayType returns the array type new([N]T) allocates, by
// the type information.
func newCallUnnamedArrayType(call *ast.CallExpr) (types.Type, bool) {
	typeInfo := GetTypeInfo()
	if typeInfo == nil || len(call.Args) == 0 {
		return nil, false
	}
	typ := typeInfo.GetType(call.Args[0])
	if _, ok := types.Unalias(typ).(*types.Array); !ok {
		return nil, false
	}
	return typ, true
}

func newCallAllocatesFunctionSlot(call *ast.CallExpr) bool {
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		return false
	}
	typ := typeInfo.GetType(call)
	if typ == nil {
		return false
	}
	ptr, ok := types.Unalias(typ).(*types.Pointer)
	if !ok {
		return false
	}
	return isFunctionSignatureType(ptr.Elem())
}

func rustDefaultConstructorExpression(rustType string) string {
	if idx := strings.Index(rustType, "<"); idx != -1 {
		return rustType[:idx] + "::" + rustType[idx:] + "::default()"
	}
	return rustType + "::default()"
}

// transpileComplex handles the complex() builtin function
func transpileComplex(out *strings.Builder, call *ast.CallExpr) {
	if len(call.Args) != 2 {
		return
	}

	componentType := complexBuiltinComponentRustType(call)
	// The program has complex numbers: the helpers that print, copy and
	// compare a value held in an interface get their complex cases.
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsGoComplexDisplay = true
	}
	WriteWrapperPrefix(out)
	out.WriteString("num::Complex::new(")
	writeNumericConversionValue(out, call.Args[0])
	out.WriteString(" as ")
	out.WriteString(componentType)
	out.WriteString(", ")
	writeNumericConversionValue(out, call.Args[1])
	out.WriteString(" as ")
	out.WriteString(componentType)
	out.WriteString(")")
	WriteWrapperSuffix(out)
}

func complexBuiltinComponentRustType(call *ast.CallExpr) string {
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		return "f64"
	}
	typ := typeInfo.GetType(call)
	if typ == nil {
		return "f64"
	}
	basic, ok := types.Unalias(typ).Underlying().(*types.Basic)
	if !ok {
		return "f64"
	}
	if basic.Kind() == types.Complex64 {
		return "f32"
	}
	return "f64"
}

// transpileReal handles the real() builtin function
func transpileReal(out *strings.Builder, call *ast.CallExpr) {
	if len(call.Args) != 1 {
		return
	}

	// The part is a bare float, as len's result is a bare int: a print of
	// real(c) wrote the cell into go_float_string.
	writeComplexComponentValue(out, call.Args[0], "re")
}

// transpileImag handles the imag() builtin function
func transpileImag(out *strings.Builder, call *ast.CallExpr) {
	if len(call.Args) != 1 {
		return
	}

	writeComplexComponentValue(out, call.Args[0], "im")
}

func writeComplexComponentValue(out *strings.Builder, expr ast.Expr, component string) {
	// A constant such as 2i is written as the num::Complex itself
	// (writeComplexConstant).
	var constant strings.Builder
	if writeComplexConstant(&constant, expr) {
		out.WriteString(constant.String())
		out.WriteString(".")
		out.WriteString(component)
		return
	}
	// A named complex constant is a Rust constant (complexConstantDecl),
	// as is a bare result.
	if isExpressionResultBare(expr) || isComplexConstantName(expr) {
		TranspileExpression(out, expr)
		out.WriteString(".")
		out.WriteString(component)
		return
	}
	// So is arithmetic on complex values: real(c*c), imag(-c).
	switch e := unwrapParens(expr).(type) {
	case *ast.BinaryExpr:
		out.WriteString("(")
		TranspileExpression(out, e)
		out.WriteString(").")
		out.WriteString(component)
		return
	case *ast.UnaryExpr:
		if e.Op == token.SUB || e.Op == token.ADD {
			out.WriteString("(")
			TranspileExpression(out, e)
			out.WriteString(").")
			out.WriteString(component)
			return
		}
	}
	// The block lets go of the lock: []float64{real(c), imag(c)} took it
	// twice in one statement and waited on itself.
	out.WriteString("{ let __part = (*")
	TranspileExpressionContext(out, expr, LValue)
	WriteBorrowMethod(out, false)
	out.WriteString(".as_ref().unwrap()).")
	out.WriteString(component)
	out.WriteString("; __part }")
}

// Helper function to format maps like Go does
func generateMapFormatter(out *strings.Builder) {
	TrackImport("BTreeMap")
	TrackImport("Display")
	TrackImport("Ord")

	if NeedsConcurrentWrapper() {
		TrackImport("Arc")
		TrackImport("Mutex")
		out.WriteString(`fn format_map<K: Display + Ord + Clone, V>(map: &Arc<GoCell<Option<BTreeMap<K, Arc<GoCell<Option<V>>>>>>>) -> String
where
    V: Display + Clone,
{
    format_map_nil(map, "<nil>")
}

// format_map_nil prints a value the map holds no value for as __nil_text:
// [] for a nil slice, as Go prints one.
fn format_map_nil<K: Display + Ord + Clone, V>(map: &Arc<GoCell<Option<BTreeMap<K, Arc<GoCell<Option<V>>>>>>>, __nil_text: &str) -> String
where
    V: Display + Clone,
{
    // The entries are copied out first, in key order, so a value's String
    // method that reads this map does not wait on the lock printing holds.
    let items: Option<Vec<(K, Arc<GoCell<Option<V>>>)>> = { let guard = map.lock().unwrap(); guard.as_ref().map(|m| m.iter().map(|(k, v)| (k.clone(), v.clone())).collect()) };
    if let Some(items) = items {
        let formatted: Vec<String> = items
            .iter()
            .map(|(k, v)| {
                // The value is copied out too, so its String method may
                // read its own entry.
                let value = { let v_guard = v.lock().unwrap(); v_guard.clone() };
                if let Some(ref val) = value {
                    format!("{}:{}", go_display_value(k), go_display_value(val))
                } else {
                    format!("{}:{}", go_display_value(k), __nil_text)
                }
            })
            .collect();

        format!("map[{}]", formatted.join(" "))
    } else {
        "map[]".to_string()
    }
}
`)
	} else {
		TrackImport("Rc")
		TrackImport("RefCell")
		out.WriteString(`fn format_map<K: Display + Ord + Clone, V>(map: &Rc<RefCell<Option<BTreeMap<K, Rc<RefCell<Option<V>>>>>>>) -> String
where
    V: Display + Clone,
{
    format_map_nil(map, "<nil>")
}

// format_map_nil prints a value the map holds no value for as __nil_text:
// [] for a nil slice, as Go prints one.
fn format_map_nil<K: Display + Ord + Clone, V>(map: &Rc<RefCell<Option<BTreeMap<K, Rc<RefCell<Option<V>>>>>>>, __nil_text: &str) -> String
where
    V: Display + Clone,
{
    // The entries are copied out first, in key order, so a value's String
    // method that reads this map does not wait on the lock printing holds.
    let items: Option<Vec<(K, Rc<RefCell<Option<V>>>)>> = { let guard = map.borrow(); guard.as_ref().map(|m| m.iter().map(|(k, v)| (k.clone(), v.clone())).collect()) };
    if let Some(items) = items {
        let formatted: Vec<String> = items
            .iter()
            .map(|(k, v)| {
                // The value is copied out too, so its String method may
                // read its own entry.
                let value = { let v_guard = v.borrow(); v_guard.clone() };
                if let Some(ref val) = value {
                    format!("{}:{}", go_display_value(k), go_display_value(val))
                } else {
                    format!("{}:{}", go_display_value(k), __nil_text)
                }
            })
            .collect();

        format!("map[{}]", formatted.join(" "))
    } else {
        "map[]".to_string()
    }
}
`)
	}
}

// Helper function to format slices like Go does
func generateSliceFormatter(out *strings.Builder, includeWrappedValues bool, includeWrappedStringer bool) {
	TrackImport("Display")
	if NeedsConcurrentWrapper() {
		TrackImport("Arc")
		TrackImport("Mutex")
		if goSliceModeEnabled() {
			// The lock is let go before the elements print: an element's
			// String method may read the slice again, and a second lock of
			// the mutex on this thread would wait forever. A GoSlice's
			// clone is its header, which shares the elements.
			out.WriteString(`fn format_slice<T, C>(slice: &Arc<GoCell<Option<C>>>) -> String
where
    C: AsRef<[T]> + Clone,
    T: Display,
{
    let __header = slice.lock().unwrap().clone();
    if let Some(ref s) = __header {
        let formatted: Vec<String> = s.as_ref().iter().map(|v| go_display_value(v)).collect();
        format!("[{}]", formatted.join(" "))
    } else {
        "[]".to_string()
    }
}
`)
		} else {
			out.WriteString(`fn format_slice<T, C>(slice: &Arc<GoCell<Option<C>>>) -> String
where
    C: AsRef<[T]>,
    T: Display,
{
    let guard = slice.lock().unwrap();
    if let Some(ref s) = *guard {
        let formatted: Vec<String> = s.as_ref().iter().map(|v| go_display_value(v)).collect();
        format!("[{}]", formatted.join(" "))
    } else {
        "[]".to_string()
    }
}
`)
		}
		out.WriteString(`
fn format_slice_values<T>(slice: &[T]) -> String
where
    T: Display,
{
    let formatted: Vec<String> = slice.iter().map(|v| go_display_value(v)).collect();
    format!("[{}]", formatted.join(" "))
}

fn format_slice_wrapped<T, C>(slice: &Arc<GoCell<Option<C>>>) -> String
where
    C: AsRef<[Arc<GoCell<Option<T>>>]>,
    T: Display,
{
    let guard = slice.lock().unwrap();
    if let Some(ref s) = *guard {
        let formatted: Vec<String> = s.as_ref().iter().map(|v| {
            let inner = v.lock().unwrap();
            match inner.as_ref() {
                Some(value) => format!("&{}", value),
                None => "<nil>".to_string(),
            }
        }).collect();
        format!("[{}]", formatted.join(" "))
    } else {
        "[]".to_string()
    }
}
`)
		if includeWrappedValues {
			out.WriteString(`

fn format_slice_wrapped_values<T>(slice: &[Arc<GoCell<Option<T>>>]) -> String
where
    T: Display,
{
    let formatted: Vec<String> = slice.iter().map(|v| {
        let inner = v.lock().unwrap();
        match inner.as_ref() {
            Some(value) => format!("&{}", value),
            None => "<nil>".to_string(),
        }
    }).collect();
    format!("[{}]", formatted.join(" "))
}
`)
		}
		if includeWrappedStringer {
			out.WriteString(`

// A slice of pointers whose element type's String has a pointer receiver:
// each pointee prints as text gives it, from a copy (#467). The pointers
// are copied out first, and the slice's lock released, since String can
// read the slice again.
fn format_slice_wrapped_text<T, C>(slice: &Arc<GoCell<Option<C>>>, text: fn(&T) -> String) -> String
where
    C: AsRef<[Arc<GoCell<Option<T>>>]>,
    T: Clone,
{
    let __elems: Option<std::vec::Vec<Arc<GoCell<Option<T>>>>> = { let guard = slice.lock().unwrap(); guard.as_ref().map(|s| s.as_ref().to_vec()) };
    match __elems {
        Some(s) => format_slice_wrapped_text_values(&s, text),
        None => "[]".to_string(),
    }
}

// A slice of slices of such pointers, [][]*T, row by row.
fn format_nested_slice_wrapped_text<T, C, Inner>(slice: &Arc<GoCell<Option<C>>>, text: fn(&T) -> String) -> String
where
    C: AsRef<[Inner]>,
    Inner: AsRef<[Arc<GoCell<Option<T>>>]>,
    T: Clone,
{
    let __rows: Option<std::vec::Vec<std::vec::Vec<Arc<GoCell<Option<T>>>>>> = { let guard = slice.lock().unwrap(); guard.as_ref().map(|s| s.as_ref().iter().map(|inner| inner.as_ref().to_vec()).collect::<std::vec::Vec<_>>()) };
    match __rows {
        Some(rows) => format!("[{}]", rows.iter().map(|row| format_slice_wrapped_text_values(row, text)).collect::<std::vec::Vec<_>>().join(" ")),
        None => "[]".to_string(),
    }
}

fn format_slice_wrapped_text_values<T: Clone>(slice: &[Arc<GoCell<Option<T>>>], text: fn(&T) -> String) -> String {
    let formatted: Vec<String> = slice.iter().map(|v| {
        let __pointee = (*v.lock().unwrap()).clone();
        match __pointee.as_ref() {
            Some(value) => text(value),
            None => "<nil>".to_string(),
        }
    }).collect();
    format!("[{}]", formatted.join(" "))
}

fn format_slice_wrapped_stringer<T, C>(slice: &Arc<GoCell<Option<C>>>) -> String
where
    C: AsRef<[Arc<GoCell<Option<T>>>]>,
    T: Display,
{
    let guard = slice.lock().unwrap();
    if let Some(ref s) = *guard {
        format_slice_wrapped_stringer_values(s.as_ref())
    } else {
        "[]".to_string()
    }
}

fn format_slice_wrapped_stringer_values<T>(slice: &[Arc<GoCell<Option<T>>>]) -> String
where
    T: Display,
{
    let formatted: Vec<String> = slice.iter().map(|v| {
        let inner = v.lock().unwrap();
        match inner.as_ref() {
            Some(value) => value.to_string(),
            None => "<nil>".to_string(),
        }
    }).collect();
    format!("[{}]", formatted.join(" "))
}
`)
		}
	} else {
		TrackImport("Rc")
		TrackImport("RefCell")
		out.WriteString(`fn format_slice<T, C>(slice: &Rc<RefCell<Option<C>>>) -> String
where
    C: AsRef<[T]>,
    T: Display,
{
    let guard = slice.borrow();
    if let Some(ref s) = *guard {
        let formatted: Vec<String> = s.as_ref().iter().map(|v| go_display_value(v)).collect();
        format!("[{}]", formatted.join(" "))
    } else {
        "[]".to_string()
    }
}

fn format_slice_values<T>(slice: &[T]) -> String
where
    T: Display,
{
    let formatted: Vec<String> = slice.iter().map(|v| go_display_value(v)).collect();
    format!("[{}]", formatted.join(" "))
}

fn format_slice_wrapped<T, C>(slice: &Rc<RefCell<Option<C>>>) -> String
where
    C: AsRef<[Rc<RefCell<Option<T>>>]>,
    T: Display,
{
    let guard = slice.borrow();
    if let Some(ref s) = *guard {
        let formatted: Vec<String> = s.as_ref().iter().map(|v| {
            let inner = v.borrow();
            match inner.as_ref() {
                Some(value) => format!("&{}", value),
                None => "<nil>".to_string(),
            }
        }).collect();
        format!("[{}]", formatted.join(" "))
    } else {
        "[]".to_string()
    }
}
`)
		if includeWrappedValues {
			out.WriteString(`

fn format_slice_wrapped_values<T>(slice: &[Rc<RefCell<Option<T>>>]) -> String
where
    T: Display,
{
    let formatted: Vec<String> = slice.iter().map(|v| {
        let inner = v.borrow();
        match inner.as_ref() {
            Some(value) => format!("&{}", value),
            None => "<nil>".to_string(),
        }
    }).collect();
    format!("[{}]", formatted.join(" "))
}
`)
		}
		if includeWrappedStringer {
			out.WriteString(`

// A slice of pointers whose element type's String has a pointer receiver:
// each pointee prints as text gives it, from a copy (#467). The pointers
// are copied out first, and the slice's lock released, since String can
// read the slice again.
fn format_slice_wrapped_text<T, C>(slice: &Rc<RefCell<Option<C>>>, text: fn(&T) -> String) -> String
where
    C: AsRef<[Rc<RefCell<Option<T>>>]>,
    T: Clone,
{
    let __elems: Option<std::vec::Vec<Rc<RefCell<Option<T>>>>> = { let guard = slice.borrow(); guard.as_ref().map(|s| s.as_ref().to_vec()) };
    match __elems {
        Some(s) => format_slice_wrapped_text_values(&s, text),
        None => "[]".to_string(),
    }
}

// A slice of slices of such pointers, [][]*T, row by row.
fn format_nested_slice_wrapped_text<T, C, Inner>(slice: &Rc<RefCell<Option<C>>>, text: fn(&T) -> String) -> String
where
    C: AsRef<[Inner]>,
    Inner: AsRef<[Rc<RefCell<Option<T>>>]>,
    T: Clone,
{
    let __rows: Option<std::vec::Vec<std::vec::Vec<Rc<RefCell<Option<T>>>>>> = { let guard = slice.borrow(); guard.as_ref().map(|s| s.as_ref().iter().map(|inner| inner.as_ref().to_vec()).collect::<std::vec::Vec<_>>()) };
    match __rows {
        Some(rows) => format!("[{}]", rows.iter().map(|row| format_slice_wrapped_text_values(row, text)).collect::<std::vec::Vec<_>>().join(" ")),
        None => "[]".to_string(),
    }
}

fn format_slice_wrapped_text_values<T: Clone>(slice: &[Rc<RefCell<Option<T>>>], text: fn(&T) -> String) -> String {
    let formatted: Vec<String> = slice.iter().map(|v| {
        let __pointee = (*v.borrow()).clone();
        match __pointee.as_ref() {
            Some(value) => text(value),
            None => "<nil>".to_string(),
        }
    }).collect();
    format!("[{}]", formatted.join(" "))
}

fn format_slice_wrapped_stringer<T, C>(slice: &Rc<RefCell<Option<C>>>) -> String
where
    C: AsRef<[Rc<RefCell<Option<T>>>]>,
    T: Display,
{
    let guard = slice.borrow();
    if let Some(ref s) = *guard {
        format_slice_wrapped_stringer_values(s.as_ref())
    } else {
        "[]".to_string()
    }
}

fn format_slice_wrapped_stringer_values<T>(slice: &[Rc<RefCell<Option<T>>>]) -> String
where
    T: Display,
{
    let formatted: Vec<String> = slice.iter().map(|v| {
        let inner = v.borrow();
        match inner.as_ref() {
            Some(value) => value.to_string(),
            None => "<nil>".to_string(),
        }
    }).collect();
    format!("[{}]", formatted.join(" "))
}
`)
		}
	}
}

func generateNestedSliceFormatter(out *strings.Builder) {
	TrackImport("Display")
	if NeedsConcurrentWrapper() {
		TrackImport("Arc")
		TrackImport("Mutex")
		out.WriteString(`fn format_nested_slice<T, C, Inner>(slice: &Arc<GoCell<Option<C>>>) -> String
where
    C: AsRef<[Inner]>,
    Inner: AsRef<[T]>,
    T: Display,
{
    let guard = slice.lock().unwrap();
    if let Some(ref s) = *guard {
        format_nested_slice_values(s.as_ref())
    } else {
        "[]".to_string()
    }
}
`)
	} else {
		TrackImport("Rc")
		TrackImport("RefCell")
		out.WriteString(`fn format_nested_slice<T, C, Inner>(slice: &Rc<RefCell<Option<C>>>) -> String
where
    C: AsRef<[Inner]>,
    Inner: AsRef<[T]>,
    T: Display,
{
    let guard = slice.borrow();
    if let Some(ref s) = *guard {
        format_nested_slice_values(s.as_ref())
    } else {
        "[]".to_string()
    }
}
`)
	}
	out.WriteString(`fn format_nested_slice_values<T, Inner>(slice: &[Inner]) -> String
where
    Inner: AsRef<[T]>,
    T: Display,
{
    let formatted: Vec<String> = slice.iter().map(|inner| format_slice_values(inner.as_ref())).collect();
    format!("[{}]", formatted.join(" "))
}
`)
}

// generateNestedSliceWrappedFormatter emits format_nested_slice_wrapped, the
// variant for a nested slice whose innermost elements are wrapped handles
// (e.g. [][]*T). It formats each inner row via format_slice_wrapped_values,
// which unwraps the handles, so the innermost T only needs Display.
func generateNestedSliceWrappedFormatter(out *strings.Builder) {
	TrackImport("Display")
	if NeedsConcurrentWrapper() {
		TrackImport("Arc")
		TrackImport("Mutex")
		out.WriteString(`fn format_nested_slice_wrapped<T, C, Inner>(slice: &Arc<GoCell<Option<C>>>) -> String
where
    C: AsRef<[Inner]>,
    Inner: AsRef<[Arc<GoCell<Option<T>>>]>,
    T: Display,
{
    let guard = slice.lock().unwrap();
    if let Some(ref s) = *guard {
        let formatted: Vec<String> = s
            .as_ref()
            .iter()
            .map(|inner| format_slice_wrapped_values(inner.as_ref()))
            .collect();
        format!("[{}]", formatted.join(" "))
    } else {
        "[]".to_string()
    }
}
`)
	} else {
		TrackImport("Rc")
		TrackImport("RefCell")
		out.WriteString(`fn format_nested_slice_wrapped<T, C, Inner>(slice: &Rc<RefCell<Option<C>>>) -> String
where
    C: AsRef<[Inner]>,
    Inner: AsRef<[Rc<RefCell<Option<T>>>]>,
    T: Display,
{
    let guard = slice.borrow();
    if let Some(ref s) = *guard {
        let formatted: Vec<String> = s
            .as_ref()
            .iter()
            .map(|inner| format_slice_wrapped_values(inner.as_ref()))
            .collect();
        format!("[{}]", formatted.join(" "))
    } else {
        "[]".to_string()
    }
}
`)
	}
}

func generateNestedPointerSliceFormatter(out *strings.Builder) {
	TrackImport("Display")
	if NeedsConcurrentWrapper() {
		TrackImport("Arc")
		TrackImport("Mutex")
		out.WriteString(`fn format_nested_pointer_slice<T, C, Inner>(slice: &Arc<GoCell<Option<C>>>) -> String
where
    C: AsRef<[Arc<GoCell<Option<Inner>>>]>,
    Inner: AsRef<[T]>,
    T: Display,
{
    let guard = slice.lock().unwrap();
    if let Some(ref s) = *guard {
        let formatted: Vec<String> = s
            .as_ref()
            .iter()
            .map(|inner| {
                let inner_guard = inner.lock().unwrap();
                match inner_guard.as_ref() {
                    Some(values) => format!("&{}", format_slice_values(values.as_ref())),
                    None => "<nil>".to_string(),
                }
            })
            .collect();
        format!("[{}]", formatted.join(" "))
    } else {
        "[]".to_string()
    }
}
`)
	} else {
		TrackImport("Rc")
		TrackImport("RefCell")
		out.WriteString(`fn format_nested_pointer_slice<T, C, Inner>(slice: &Rc<RefCell<Option<C>>>) -> String
where
    C: AsRef<[Rc<RefCell<Option<Inner>>>]>,
    Inner: AsRef<[T]>,
    T: Display,
{
    let guard = slice.borrow();
    if let Some(ref s) = *guard {
        let formatted: Vec<String> = s
            .as_ref()
            .iter()
            .map(|inner| {
                let inner_guard = inner.borrow();
                match inner_guard.as_ref() {
                    Some(values) => format!("&{}", format_slice_values(values.as_ref())),
                    None => "<nil>".to_string(),
                }
            })
            .collect();
        format!("[{}]", formatted.join(" "))
    } else {
        "[]".to_string()
    }
}
`)
	}
}

func generateNestedPointerSliceWrappedFormatter(out *strings.Builder) {
	TrackImport("Display")
	if NeedsConcurrentWrapper() {
		TrackImport("Arc")
		TrackImport("Mutex")
		out.WriteString(`fn format_nested_pointer_slice_wrapped<T, C, Inner>(slice: &Arc<GoCell<Option<C>>>) -> String
where
    C: AsRef<[Arc<GoCell<Option<Inner>>>]>,
    Inner: AsRef<[Arc<GoCell<Option<T>>>]>,
    T: Display,
{
    let guard = slice.lock().unwrap();
    if let Some(ref s) = *guard {
        let formatted: Vec<String> = s
            .as_ref()
            .iter()
            .map(|inner| {
                let inner_guard = inner.lock().unwrap();
                match inner_guard.as_ref() {
                    Some(values) => format!("&{}", format_slice_wrapped_values(values.as_ref())),
                    None => "<nil>".to_string(),
                }
            })
            .collect();
        format!("[{}]", formatted.join(" "))
    } else {
        "[]".to_string()
    }
}
`)
	} else {
		TrackImport("Rc")
		TrackImport("RefCell")
		out.WriteString(`fn format_nested_pointer_slice_wrapped<T, C, Inner>(slice: &Rc<RefCell<Option<C>>>) -> String
where
    C: AsRef<[Rc<RefCell<Option<Inner>>>]>,
    Inner: AsRef<[Rc<RefCell<Option<T>>>]>,
    T: Display,
{
    let guard = slice.borrow();
    if let Some(ref s) = *guard {
        let formatted: Vec<String> = s
            .as_ref()
            .iter()
            .map(|inner| {
                let inner_guard = inner.borrow();
                match inner_guard.as_ref() {
                    Some(values) => format!("&{}", format_slice_wrapped_values(values.as_ref())),
                    None => "<nil>".to_string(),
                }
            })
            .collect();
        format!("[{}]", formatted.join(" "))
    } else {
        "[]".to_string()
    }
}
`)
	}
}

// transpilePanic handles the panic() builtin function
func transpilePanic(out *strings.Builder, call *ast.CallExpr) {
	if len(call.Args) > 0 && writeConcurrentPanicPayloadArg(out, call.Args[0]) {
		return
	}
	if len(call.Args) > 0 && writeSingleThreadPanicValueArg(out, call.Args[0]) {
		return
	}
	if len(call.Args) > 0 && writePanicAnyArg(out, call.Args[0]) {
		return
	}
	// The value is raised as a String, never as a &'static str: Rust raises
	// its own runtime errors, such as a division by zero, as a &'static str,
	// so a Go string that reads like one keeps its text (DEV-194).
	out.WriteString("std::panic::panic_any(format!(")
	if len(call.Args) > 0 {
		// Check if the argument is a string literal
		if lit, ok := call.Args[0].(*ast.BasicLit); ok && lit.Kind == token.STRING {
			// String literal - use it directly
			out.WriteString(RustStringLiteral(lit.Value))
		} else if callExpr, ok := call.Args[0].(*ast.CallExpr); ok {
			// fmt.Errorf / fmt.Sprintf - extract the format string directly
			// so the panic message is a bare string rather than the wrapped
			// Arc<GoCell<Option<String>>> that fmt.Sprintf would normally emit.
			if sel, ok := callExpr.Fun.(*ast.SelectorExpr); ok {
				if pkg, ok := sel.X.(*ast.Ident); ok && pkg.Name == "fmt" && (sel.Sel.Name == "Errorf" || sel.Sel.Name == "Sprintf") {
					if len(callExpr.Args) > 0 {
						if literal, ok := expandedFormat(callExpr, 0); ok {
							format := convertFormatString(literal)
							out.WriteString(format)
							for i := 1; i < len(callExpr.Args); i++ {
								out.WriteString(", ")
								transpilePrintArg(out, callExpr.Args[i])
							}
						} else {
							out.WriteString("\"{}\", ")
							writeRuntimeFormatCall(out, callExpr.Args[0], callExpr.Args[1:], callExpr.Ellipsis.IsValid(), sel.Sel.Name == "Errorf")
						}
					}
				} else {
					writePanicDisplayArg(out, call.Args[0])
				}
			} else {
				writePanicDisplayArg(out, call.Args[0])
			}
		} else {
			writePanicDisplayArg(out, call.Args[0])
		}
	} else {
		out.WriteString("\"explicit panic\"")
	}
	out.WriteString("))")
}

func writeConcurrentPanicPayloadArg(out *strings.Builder, arg ast.Expr) bool {
	if !NeedsConcurrentWrapper() {
		return false
	}
	if ident, ok := arg.(*ast.Ident); ok && ident.Name == "nil" {
		return false
	}
	out.WriteString("std::panic::panic_any(")
	if isEmptyInterfaceValueExpr(arg) {
		if !writeExistingAnyBoxClone(out, arg) {
			return false
		}
	} else {
		writeInterfaceBoxedValue(out, arg)
	}
	out.WriteString(")")
	return true
}

// writeSingleThreadPanicValueArg raises panic(v), for v anything but a
// string, in a program without goroutines whose package calls recover():
// the payload is v's text, which an unrecovered panic prints, and
// go_panic_value keeps v itself for recover(), so r.(error) or r.(*T) of a
// recovered panic(err) or panic(&T{...}) finds the value. Raised as text
// alone, recover() gave back a string.
func writeSingleThreadPanicValueArg(out *strings.Builder, arg ast.Expr) bool {
	if NeedsConcurrentWrapper() || !packageCallsRecover() {
		return false
	}
	if ident, ok := unwrapParens(arg).(*ast.Ident); ok && ident.Name == "nil" {
		return false
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		return false
	}
	typ := typeInfo.GetType(arg)
	if typ == nil {
		return false
	}
	if basic, ok := types.Unalias(typ).(*types.Basic); ok && basic.Info()&types.IsString != 0 {
		// A string payload is the string already.
		return false
	}
	var boxed strings.Builder
	if isEmptyInterfaceValueExpr(arg) {
		if !writeExistingAnyBoxClone(&boxed, arg) {
			return false
		}
	} else {
		writeInterfaceBoxedValue(&boxed, arg)
	}
	NeedPanicRecover()
	NeedFormatAny()
	out.WriteString("{ let __panic_value: Box<dyn Any> = ")
	out.WriteString(boxed.String())
	out.WriteString("; let __panic_text = format_any(__panic_value.as_ref()); go_panic_value(__panic_value, __panic_text) }")
	return true
}

func writePanicAnyArg(out *strings.Builder, arg ast.Expr) bool {
	if !isEmptyInterfaceValueExpr(arg) {
		return false
	}
	if ident, ok := arg.(*ast.Ident); ok && ident.Name == "nil" {
		return false
	}
	if NeedsConcurrentWrapper() {
		out.WriteString("std::panic::panic_any(")
		if !writeExistingAnyBoxClone(out, arg) {
			return false
		}
		out.WriteString(")")
		return true
	}
	NeedFormatAny()
	out.WriteString("panic!(\"{}\", { let __any_holder = ")
	TranspileExpressionContext(out, arg, LValue)
	out.WriteString(".clone(); let __any_guard = __any_holder")
	WriteBorrowMethod(out, false)
	out.WriteString("; format_any(__any_guard.as_ref().expect(\"nil interface in panic argument\").as_ref()) })")
	return true
}

// writePanicDisplayArg emits `"{}", <unwrapped arg>` so panic! can format
// any Go value via its Display impl. Wrapped values (variables, calls,
// field accesses) get .borrow().as_ref().unwrap() to reach the inner T;
// bare values (struct/composite literals) are passed through directly.
func writePanicDisplayArg(out *strings.Builder, arg ast.Expr) {
	out.WriteString("\"{}\", ")
	typeInfo := GetTypeInfo()
	if typeInfo != nil && typeInfo.ReturnsWrappedValue(arg) {
		out.WriteString("(*")
		TranspileExpressionContext(out, arg, LValue)
		WriteBorrowMethod(out, false)
		out.WriteString(".as_ref().unwrap())")
		return
	}
	TranspileExpression(out, arg)
}

// transpileRecover handles the recover() builtin function
func transpileRecover(out *strings.Builder, call *ast.CallExpr) {
	if NeedsConcurrentWrapper() || packageCallsRecover() {
		NeedPanicRecover()
		// A runtime error is recovered as an error handle, which the
		// interface helpers print and copy.
		RegisterOpaqueErrorAnyPayload()
		out.WriteString("go_recover()")
		return
	}
	// In Rust, we can use std::panic::catch_unwind for similar functionality
	// For now, we'll generate a placeholder that returns None
	// A proper implementation would need to track defer context and use catch_unwind
	// This is a simplified version that always returns None
	// Don't use WriteWrapperPrefix as it adds Some() which we don't want for None
	anyType := rustAnyTraitObject()
	if NeedsConcurrentWrapper() {
		TrackImport("Arc")
		TrackImport("Mutex")
		out.WriteString("Arc::new(GoCell::new(None::<")
		out.WriteString(anyType)
		out.WriteString(">))")
	} else {
		TrackImport("Rc")
		TrackImport("RefCell")
		out.WriteString("Rc::new(RefCell::new(None::<")
		out.WriteString(anyType)
		out.WriteString(">))")
	}
}

// transpileTimeSleep handles the time.Sleep function
func transpileTimeSleep(out *strings.Builder, call *ast.CallExpr) {
	// Track that we need time and thread imports
	TrackImport("thread")
	TrackImport("time::Duration")

	if len(call.Args) > 0 {
		// time.Sleep takes a Duration in nanoseconds in Go
		// We need to convert to milliseconds for Rust's Duration::from_millis
		// Handle different cases of duration arguments

		// Check if it's a simple multiplication like 500 * time.Millisecond
		if binOp, ok := call.Args[0].(*ast.BinaryExpr); ok && binOp.Op == token.MUL {
			if multiplier, unit, ok := durationBinaryParts(binOp); ok {
				// time.Duration(n) * time.Millisecond: the count is n.
				var countExpr ast.Expr
				if conv, isCall := unwrapParens(multiplier).(*ast.CallExpr); isCall && len(conv.Args) == 1 {
					if typeInfo := GetTypeInfo(); typeInfo != nil && typeInfo.IsTypeConversion(conv) && isTimeDurationType(typeInfo.GetType(conv)) {
						countExpr = conv.Args[0]
					}
				}
				writeCount := func(expr ast.Expr) {
					if countExpr != nil {
						out.WriteString("(")
						TranspileExpression(out, countExpr)
						out.WriteString(") as u64")
						return
					}
					TranspileExpression(out, expr)
				}
				out.WriteString("std::thread::sleep(std::time::Duration::")
				switch unit {
				case "Millisecond":
					out.WriteString("from_millis(")
					writeCount(multiplier)
				case "Second":
					out.WriteString("from_secs(")
					writeCount(multiplier)
				case "Microsecond":
					out.WriteString("from_micros(")
					writeCount(multiplier)
				case "Nanosecond":
					out.WriteString("from_nanos(")
					writeCount(multiplier)
				case "Minute":
					out.WriteString("from_secs(60 * ")
					writeCount(multiplier)
				case "Hour":
					out.WriteString("from_secs(3600 * ")
					writeCount(multiplier)
				default:
					// Unknown unit, default to milliseconds
					out.WriteString("from_millis(")
					writeCount(multiplier)
				}

				if unit == "Minute" || unit == "Hour" {
					out.WriteString(")")
				}
				out.WriteString("))")
				return
			}
		}

		// A constant duration, time.Millisecond, is its count of
		// nanoseconds.
		if typeInfo := GetTypeInfo(); typeInfo != nil && typeInfo.info != nil {
			if tv, ok := typeInfo.info.Types[call.Args[0]]; ok && tv.Value != nil {
				if nanos, exact := constant.Int64Val(constant.ToInt(tv.Value)); exact {
					if nanos < 0 {
						nanos = 0
					}
					out.WriteString("std::thread::sleep(std::time::Duration::from_nanos(")
					out.WriteString(strconv.FormatInt(nanos, 10))
					out.WriteString("))")
					return
				}
			}
		}
		// A time.Duration value is a std::time::Duration already.
		if !isConstantExpression(call.Args[0]) {
			if typeInfo := GetTypeInfo(); typeInfo != nil && isTimeDurationType(typeInfo.GetType(call.Args[0])) {
				out.WriteString("std::thread::sleep(")
				TranspileExpression(out, call.Args[0])
				out.WriteString(")")
				return
			}
		}
		// Fallback: assume it's a duration in nanoseconds
		out.WriteString("std::thread::sleep(std::time::Duration::from_nanos(")
		TranspileExpression(out, call.Args[0])
		out.WriteString(" as u64))")
	}
}

func transpileClose(out *strings.Builder, call *ast.CallExpr) {
	if len(call.Args) > 0 {
		writeChannelExpression(out, call.Args[0])
		out.WriteString(".close()")
	}
}

// stdlibSelectorMappings maps non-call stdlib selectors (constants, etc.) to Rust expressions.
// Used by TranspileExpression for SelectorExpr when the selector is on a stdlib package.
var stdlibSelectorMappings = map[string]string{
	"math.E":           "std::f64::consts::E",
	"math.Pi":          "std::f64::consts::PI",
	"time.Hour":        "std::time::Duration::from_secs(3600)",
	"time.Minute":      "std::time::Duration::from_secs(60)",
	"time.Second":      "std::time::Duration::from_secs(1)",
	"time.Millisecond": "std::time::Duration::from_millis(1)",
	"time.Microsecond": "std::time::Duration::from_micros(1)",
	"time.Nanosecond":  "std::time::Duration::from_nanos(1)",
}

// GetStdlibSelectorMapping returns the Rust expression for a stdlib selector constant,
// or empty string if no mapping exists.
func GetStdlibSelectorMapping(pkgName, selName string) string {
	key := pkgName + "." + selName
	if key == "os.Args" {
		NeedOsArgs()
		return "go_os_args()"
	}
	if rustExpr, ok := stdlibSelectorMappings[key]; ok {
		return rustExpr
	}
	return ""
}

func transpileTimeNow(out *strings.Builder, call *ast.CallExpr) {
	NeedGoTime()
	WriteWrapperPrefix(out)
	out.WriteString("GoTime::now()")
	out.WriteString(")))")
}

func transpileTimeUnix(out *strings.Builder, call *ast.CallExpr) {
	NeedGoTime()
	if writeTimeUnixExpandedMultiResult(out, call) {
		return
	}
	WriteWrapperPrefix(out)
	out.WriteString("GoTime::from_unix(")
	if len(call.Args) > 0 {
		writeUnwrappedForFormat(out, call.Args[0])
	} else {
		out.WriteString("0")
	}
	out.WriteString(" as i64, ")
	if len(call.Args) > 1 {
		writeUnwrappedForFormat(out, call.Args[1])
	} else {
		out.WriteString("0")
	}
	out.WriteString(" as i64)")
	out.WriteString(")))")
}

func writeTimeUnixExpandedMultiResult(out *strings.Builder, call *ast.CallExpr) bool {
	sig, ok := callSignatureFromTypeInfo(call)
	if !ok || sig == nil || sig.Params() == nil || sig.Variadic() || sig.Params().Len() != 2 {
		return false
	}
	inner, innerSig, ok := singleMultiResultCallArgumentForParams(call, sig.Params())
	if !ok || innerSig == nil || innerSig.Results() == nil || innerSig.Results().Len() != 2 {
		return false
	}

	WriteWrapperPrefix(out)
	out.WriteString("{ ")
	writeExpandedMultiResultArgBinding(out, inner, innerSig.Results())
	out.WriteString("GoTime::from_unix(__multi_arg_0 as i64, __multi_arg_1 as i64) }")
	out.WriteString(")))")
	return true
}

func transpileTimeAfter(out *strings.Builder, call *ast.CallExpr) {
	NeedGoAfter()
	TrackImport("time::Duration")
	// time.After returns a channel that fires after a duration
	NeedGoChannel()
	out.WriteString("go_channel_after(")
	if len(call.Args) > 0 {
		transpileDurationArg(out, call.Args[0])
	}
	out.WriteString(")")
}

func transpileTimeNewTicker(out *strings.Builder, call *ast.CallExpr) {
	NeedGoTicker()
	TrackImport("time::Duration")
	WriteWrapperPrefix(out)
	out.WriteString("go_new_ticker(")
	if len(call.Args) > 0 {
		transpileDurationArg(out, call.Args[0])
	}
	out.WriteString(")")
	out.WriteString(")))")
}

func transpileTimeNewTimer(out *strings.Builder, call *ast.CallExpr) {
	NeedGoTimer()
	TrackImport("time::Duration")
	WriteWrapperPrefix(out)
	out.WriteString("go_new_timer(")
	if len(call.Args) > 0 {
		transpileDurationArg(out, call.Args[0])
	}
	out.WriteString(")")
	out.WriteString(")))")
}

func transpileTimeAfterFunc(out *strings.Builder, call *ast.CallExpr) {
	NeedGoTimer()
	TrackImport("time::Duration")
	WriteWrapperPrefix(out)
	out.WriteString("go_after_func(")
	if len(call.Args) > 0 {
		transpileDurationArg(out, call.Args[0])
	} else {
		out.WriteString("std::time::Duration::from_secs(0)")
	}
	out.WriteString(", ")
	if len(call.Args) > 1 {
		writeTimeAfterFuncCallback(out, call.Args[1])
	} else {
		writeUnsupportedTimeAfterFuncCallback(out)
	}
	out.WriteString(")")
	out.WriteString(")))")
}

func writeTimeAfterFuncCallback(out *strings.Builder, arg ast.Expr) {
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		writeUnsupportedTimeAfterFuncCallback(out)
		return
	}
	sig, ok := signatureFromType(typeInfo.GetType(arg))
	if !ok || sig == nil || sig.Params().Len() != 0 || sig.Results().Len() != 0 {
		writeUnsupportedTimeAfterFuncCallback(out)
		return
	}
	if ident, ok := arg.(*ast.Ident); ok && typeInfo.IsFunction(ident) {
		out.WriteString(rustFunctionNameForUse(ident.Name))
		return
	}
	writeUnsupportedTimeAfterFuncCallback(out)
}

func writeUnsupportedTimeAfterFuncCallback(out *strings.Builder) {
	out.WriteString("move || { unimplemented!(\"time.AfterFunc callback lowering requires a named zero-argument function\") }")
}

func transpileTimeTick(out *strings.Builder, call *ast.CallExpr) {
	NeedGoTick()
	TrackImport("time::Duration")
	out.WriteString("go_tick(")
	if len(call.Args) > 0 {
		transpileDurationArg(out, call.Args[0])
	}
	out.WriteString(")")
}

func transpileContextBackground(out *strings.Builder, call *ast.CallExpr) {
	NeedGoContext()
	WriteWrapperPrefix(out)
	out.WriteString("GoContext::background()")
	out.WriteString(")))")
}

func transpileContextWithTimeout(out *strings.Builder, call *ast.CallExpr) {
	NeedGoContext()
	// context.WithTimeout(ctx, duration) returns (ctx, cancel)
	out.WriteString("GoContext::with_timeout(")
	if len(call.Args) > 0 {
		writeContextParentArg(out, call.Args[0])
	}
	out.WriteString(", ")
	if len(call.Args) > 1 {
		transpileDurationArg(out, call.Args[1])
	}
	out.WriteString(")")
}

func transpileContextWithCancel(out *strings.Builder, call *ast.CallExpr) {
	NeedGoContext()
	out.WriteString("GoContext::with_cancel(")
	if len(call.Args) > 0 {
		writeContextParentArg(out, call.Args[0])
	}
	out.WriteString(")")
}

func transpileContextWithCancelCause(out *strings.Builder, call *ast.CallExpr) {
	NeedGoContext()
	out.WriteString("GoContext::with_cancel_cause(")
	if len(call.Args) > 0 {
		writeContextParentArg(out, call.Args[0])
	}
	out.WriteString(")")
}

func writeContextParentArg(out *strings.Builder, arg ast.Expr) {
	TranspileExpressionContext(out, arg, LValue)
	out.WriteString(".clone()")
}

// transpileDurationArg handles a Go duration argument, recognizing patterns like N * time.Unit
func transpileDurationArg(out *strings.Builder, arg ast.Expr) {
	if binOp, ok := arg.(*ast.BinaryExpr); ok && binOp.Op == token.MUL {
		if multiplier, unit, ok := durationBinaryParts(binOp); ok {
			out.WriteString("std::time::Duration::")
			switch unit {
			case "Hour":
				out.WriteString("from_secs(3600 * ")
				writeTimeDurationUnitMultiplier(out, multiplier)
				out.WriteString(")")
			case "Minute":
				out.WriteString("from_secs(60 * ")
				writeTimeDurationUnitMultiplier(out, multiplier)
				out.WriteString(")")
			case "Second":
				out.WriteString("from_secs(")
				writeTimeDurationUnitMultiplier(out, multiplier)
				out.WriteString(")")
			case "Millisecond":
				out.WriteString("from_millis(")
				writeTimeDurationUnitMultiplier(out, multiplier)
				out.WriteString(")")
			case "Microsecond":
				out.WriteString("from_micros(")
				writeTimeDurationUnitMultiplier(out, multiplier)
				out.WriteString(")")
			case "Nanosecond":
				out.WriteString("from_nanos(")
				writeTimeDurationUnitMultiplier(out, multiplier)
				out.WriteString(")")
			default:
				out.WriteString("from_millis(")
				writeTimeDurationUnitMultiplier(out, multiplier)
				out.WriteString(")")
			}
			return
		}
	}
	if writeTimeDurationRawValue(out, arg) {
		return
	}
	// Fallback: treat as raw expression
	TranspileExpression(out, arg)
}

func writeTimeDurationUnitMultiplier(out *strings.Builder, multiplier ast.Expr) {
	if writeTimeDurationConversionMultiplier(out, multiplier) {
		return
	}
	TranspileExpression(out, multiplier)
}

func writeTimeDurationBinaryExpression(out *strings.Builder, expr *ast.BinaryExpr) bool {
	if expr == nil || expr.Op != token.MUL {
		return false
	}
	// Translated from source, time.Duration is an int64, not std's
	// Duration: n * time.Microsecond is ordinary integer arithmetic.
	if isSourceMappedPackagePath("time") {
		return false
	}
	if _, _, ok := durationBinaryParts(expr); !ok {
		return false
	}
	transpileDurationArg(out, expr)
	return true
}

func writeTimeDurationValue(out *strings.Builder, value ast.Expr) {
	if binOp, ok := value.(*ast.BinaryExpr); ok && binOp.Op == token.MUL {
		if _, _, ok := durationBinaryParts(binOp); ok {
			transpileDurationArg(out, value)
			return
		}
	}
	if writeTimeDurationRawValue(out, value) {
		return
	}
	if hasStdlibSelectorMapping(value) {
		TranspileExpression(out, value)
		return
	}
	if isConstantExpression(value) {
		out.WriteString("std::time::Duration::from_nanos(")
		writeConstExpressionCastValue(out, value)
		out.WriteString(" as u64)")
		return
	}
	TranspileExpression(out, value)
}

func writeTimeDurationRawValue(out *strings.Builder, value ast.Expr) bool {
	typeInfo := GetTypeInfo()
	if typeInfo == nil || !timeDurationUsesStdTimeDuration(typeInfo.GetType(value)) {
		return false
	}
	if hasStdlibSelectorMapping(value) {
		TranspileExpression(out, value)
		return true
	}
	if isConstantExpression(value) {
		out.WriteString("std::time::Duration::from_nanos(")
		writeConstExpressionCastValue(out, value)
		out.WriteString(" as u64)")
		return true
	}
	if typeInfo.ReturnsWrappedValue(value) {
		out.WriteString("(*")
		TranspileExpressionContext(out, value, LValue)
		WriteBorrowMethod(out, false)
		out.WriteString(".as_ref().unwrap()).clone()")
		return true
	}
	TranspileExpression(out, value)
	return true
}

func isTimeDurationType(typ types.Type) bool {
	named, ok := types.Unalias(typ).(*types.Named)
	if !ok || named.Obj() == nil || named.Obj().Pkg() == nil {
		return false
	}
	return named.Obj().Pkg().Path() == "time" && named.Obj().Name() == "Duration"
}

func timeDurationUsesStdTimeDuration(typ types.Type) bool {
	named, ok := types.Unalias(typ).(*types.Named)
	if !ok || !isTimeDurationType(named) {
		return false
	}
	// Translated from source, time.Duration is the int64 it is in Go.
	if isSourceMappedPackagePath("time") {
		return false
	}
	return !useStubBackedStdlibNamedIntegerInSourceMappedStdlib(named)
}

func durationBinaryParts(expr *ast.BinaryExpr) (ast.Expr, string, bool) {
	if expr == nil || expr.Op != token.MUL {
		return nil, "", false
	}
	if unit, ok := timeDurationUnitName(expr.Y); ok {
		return expr.X, unit, true
	}
	if unit, ok := timeDurationUnitName(expr.X); ok {
		return expr.Y, unit, true
	}
	return nil, "", false
}

func timeDurationUnitName(expr ast.Expr) (string, bool) {
	sel, ok := expr.(*ast.SelectorExpr)
	if !ok {
		return "", false
	}
	ident, ok := sel.X.(*ast.Ident)
	if !ok || resolveStdlibPackageName(ident.Name) != "time" {
		return "", false
	}
	switch sel.Sel.Name {
	case "Hour", "Minute", "Second", "Millisecond", "Microsecond", "Nanosecond":
		return sel.Sel.Name, true
	default:
		return "", false
	}
}

// formatArgsEachInOwnFormat rewrites print!("{} {:.2}", a, b) as
// print!("{} {}", format!("{}", a), format!("{:.2}", b)). In a program with
// goroutines reading a value locks it, and the locks a macro argument takes
// are held until the whole macro is done, so a second argument that locks
// the same value, as p.In.V and p.Age both lock p, waited forever. A
// format! of its own drops its locks when it returns. It reports false for
// a format it cannot split: fewer than two arguments, a positional or a
// computed width.
func formatArgsEachInOwnFormat(format string, args []string) (string, []string, bool) {
	if len(args) < 2 || len(format) < 2 || format[0] != '"' || format[len(format)-1] != '"' {
		return "", nil, false
	}
	body := format[1 : len(format)-1]
	var outer strings.Builder
	var specs []string
	for i := 0; i < len(body); i++ {
		c := body[i]
		switch {
		case c == '\\' && i+1 < len(body):
			outer.WriteByte(c)
			outer.WriteByte(body[i+1])
			i++
		case c == '{' && i+1 < len(body) && body[i+1] == '{':
			outer.WriteString("{{")
			i++
		case c == '}' && i+1 < len(body) && body[i+1] == '}':
			outer.WriteString("}}")
			i++
		case c == '{':
			end := strings.IndexByte(body[i:], '}')
			if end < 0 {
				return "", nil, false
			}
			spec := body[i : i+end+1]
			inner := spec[1 : len(spec)-1]
			name := inner
			if colon := strings.IndexByte(inner, ':'); colon >= 0 {
				name = inner[:colon]
			}
			if name != "" || strings.Contains(inner, "$") || strings.Contains(inner, "*") {
				return "", nil, false
			}
			specs = append(specs, spec)
			outer.WriteString("{}")
			i += end
		default:
			outer.WriteByte(c)
		}
	}
	if len(specs) != len(args) {
		return "", nil, false
	}
	wrapped := make([]string, len(args))
	for i, arg := range args {
		wrapped[i] = "format!(\"" + specs[i] + "\", " + arg + ")"
	}
	return "\"" + outer.String() + "\"", wrapped, true
}

// writeGoSliceMakeWithCapacity writes make([]T, len, cap) in GoSlice mode:
// a backing array of cap zero values, each made on its own, viewed through
// a header of length len. Reslicing up to the capacity then reads zeros.
func writeGoSliceMakeWithCapacity(out *strings.Builder, args []ast.Expr, elementType string, elementRustType string) {
	out.WriteString("{ let mut v: Vec<")
	out.WriteString(elementRustType)
	out.WriteString("> = (0..")
	writeExpressionAsUsize(out, args[2])
	out.WriteString(").map(|_| ")
	out.WriteString(elementType)
	out.WriteString(").collect(); v.truncate(")
	writeExpressionAsUsize(out, args[1])
	out.WriteString("); v }")
}

// isStructFieldSelection reports whether expr selects a struct field.
func isStructFieldSelection(expr ast.Expr) bool {
	sel, ok := unwrapParens(expr).(*ast.SelectorExpr)
	if !ok {
		return false
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.info == nil {
		return false
	}
	selection, ok := typeInfo.info.Selections[sel]
	return ok && selection.Kind() == types.FieldVal
}

// makeElementsNeedOwnValues reports whether make([]T, n) must make each
// element on its own rather than clone one zero value: a struct, or a named
// array, whose Clone shares its cells.
func makeElementsNeedOwnValues(sliceTypeExpr ast.Expr) bool {
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		return false
	}
	sliceType, ok := types.Unalias(typeInfo.GetType(sliceTypeExpr)).Underlying().(*types.Slice)
	if !ok {
		return false
	}
	// Each element of map type is a handle of its own (#318): a clone would
	// share one cell among them.
	if _, isMap := types.Unalias(sliceType.Elem()).(*types.Map); isMap {
		return true
	}
	// A Box<dyn Any> has no Clone: each []any element is a nil interface
	// value of its own.
	if isEmptyInterfaceSliceElem(sliceType.Elem()) {
		return true
	}
	return typeNeedsGoValueClone(sliceType.Elem())
}

// isEmptyInterfaceSliceElem reports whether elem, a slice's element type,
// is an empty interface, any or interface{} or a type defined as one, as
// type Value interface{}, which a slice holds as a Box<dyn Any>.
func isEmptyInterfaceSliceElem(elem types.Type) bool {
	return isEmptyInterfaceType(elem)
}

// isUntypedBasic reports whether typ is an untyped constant's or nil's type.
func isUntypedBasic(typ types.Type) bool {
	basic, ok := typ.(*types.Basic)
	return ok && basic.Info()&types.IsUntyped != 0
}

// callCallsFuncValueExpression reports whether call calls the func value of
// an expression other than a name or a selector: the result of a call, an
// element of a map or slice, a function literal, a type assertion, a
// pointer dereference or a receive.
func callCallsFuncValueExpression(call *ast.CallExpr) bool {
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.info == nil || typeInfo.IsTypeConversion(call) {
		return false
	}
	fun := unwrapParens(call.Fun)
	switch f := fun.(type) {
	case *ast.CallExpr, *ast.IndexExpr, *ast.FuncLit, *ast.TypeAssertExpr, *ast.StarExpr:
	case *ast.UnaryExpr:
		// (<-ch)(): a func value received from a channel.
		if f.Op != token.ARROW {
			return false
		}
	default:
		return false
	}
	if instantiatesGenericFunc(typeInfo, fun) {
		// f[int](x) and pkg.F[int](x) call a function, not a func value.
		return false
	}
	// Only a single result comes back in one cell.
	sig, ok := signatureFromType(typeInfo.GetType(fun))
	return ok && sig.Results().Len() == 1
}

// callHasOneResult reports whether call's callee has exactly one result.
func callHasOneResult(call *ast.CallExpr) bool {
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		return false
	}
	sig, ok := signatureFromType(typeInfo.GetType(call.Fun))
	return ok && sig.Results().Len() == 1
}

// instantiatesGenericFunc reports whether expr is f[T], pkg.F[T] or
// pkg.G[K, V] for a generic function, rather than an element of a map or
// slice.
func instantiatesGenericFunc(typeInfo *TypeInfo, expr ast.Expr) bool {
	if typeInfo == nil || typeInfo.info == nil {
		return false
	}
	var generic ast.Expr
	switch e := unwrapParens(expr).(type) {
	case *ast.IndexExpr:
		generic = e.X
	case *ast.IndexListExpr:
		generic = e.X
	default:
		return false
	}
	var name *ast.Ident
	switch x := unwrapParens(generic).(type) {
	case *ast.Ident:
		name = x
	case *ast.SelectorExpr:
		name = x.Sel
	default:
		return false
	}
	_, isFunc := typeInfo.info.Uses[name].(*types.Func)
	return isFunc
}

// writeAnyArrayPrintArg writes an array of interface{} as fmt prints it:
// each element as format_any prints a value, nil as <nil>.
func writeAnyArrayPrintArg(out *strings.Builder, arg ast.Expr, argType types.Type, elemType types.Type) bool {
	if _, isArray := types.Unalias(argType).(*types.Array); !isArray || elemType == nil || !isEmptyInterfaceType(elemType) {
		return false
	}
	NeedFormatAnySlice()
	TrackImport("Any")
	if isExpressionResultBare(arg) {
		out.WriteString("{ let __array = ")
		TranspileExpression(out, arg)
		out.WriteString("; format!(\"[{}]\", __array.iter().map(|__v| format_any(__v.as_ref())).collect::<std::vec::Vec<_>>().join(\" \")) }")
		return true
	}
	out.WriteString("{ let __array_holder = ")
	TranspileExpressionContext(out, arg, LValue)
	out.WriteString(".clone(); let __array_guard = __array_holder")
	WriteBorrowMethod(out, false)
	out.WriteString("; let __text = format!(\"[{}]\", __array_guard.as_ref().unwrap().iter().map(|__v| format_any(__v.as_ref())).collect::<std::vec::Vec<_>>().join(\" \")); __text }")
	return true
}

// pointsToUnnamedSlice reports whether typ is *[]T.
func pointsToUnnamedSlice(typ types.Type) bool {
	ptr, ok := types.Unalias(typ).(*types.Pointer)
	if !ok {
		return false
	}
	_, ok = types.Unalias(ptr.Elem()).(*types.Slice)
	return ok
}

// transpileSysrandRead fills b with the system's randomness, as
// crypto/internal/sysrand.Read does with getrandom or /dev/urandom.
// sysrand is the operating-system end of crypto/rand: it reaches os,
// syscall and internal/syscall/unix, so it is written here, as the
// runtime_rand hook is.
func transpileSysrandRead(out *strings.Builder, call *ast.CallExpr) {
	if len(call.Args) != 1 {
		return
	}
	out.WriteString("{ let __rand_holder = ")
	TranspileExpressionContext(out, call.Args[0], LValue)
	out.WriteString(".clone(); let mut __rand_guard = __rand_holder")
	WriteBorrowMethod(out, true)
	out.WriteString("; if let Some(__rand_bytes) = __rand_guard.as_mut() { if !__rand_bytes.is_empty() { let mut __rand_file = std::fs::File::open(\"/dev/urandom\").expect(\"crypto/rand: failed to open /dev/urandom\"); std::io::Read::read_exact(&mut __rand_file, __rand_bytes.as_mut_slice()).expect(\"crypto/rand: failed to read /dev/urandom\"); } } }")
}
