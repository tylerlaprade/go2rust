package main

import (
	"bytes"
	"fmt"
	"go/ast"
	"go/parser"
	"go/printer"
	"go/token"
	"go/types"
	"os"
	"strconv"
)

// log's print functions format their operands with fmt inside the log
// package. Translated from source, log is a crate of its own, and an
// interface{} value of a type the program declares is one that log's crate
// can neither name nor print: log.Println(err) panicked. Before the main
// package is translated, each call of a print function of log is written
// with its operands formatted where the call is, by fmt as the program
// translates it:
//
//	log.Printf(format, v...)  ->  log.Print(fmt.Sprintf(format, v...))
//	logger.Fatalln(a, b)      ->  logger.Fatal(fmt.Sprintln(a, b))
//	log.Panic(err)            ->  log.Panic(fmt.Sprint(err))
//
// log prints the result the same way: Print, Fatal and Panic format a single
// string operand as the string itself, and a line gets a newline only when it
// does not end in one. A call of Print, Fatal or Panic with one operand of
// type string is left as it is. A print function called as a func value or
// through an interface still formats in log's crate.

func logFormatDebugf(format string, args ...any) {
	if os.Getenv("GO2RUST_DEBUG_LOGFORMAT") != "" {
		fmt.Fprintf(os.Stderr, "Note: log calls kept as they are: "+format+"\n", args...)
	}
}

// logFormatCalls gives, for each print function of log, the function with
// one string operand it is written as and the fmt function that formats
// that operand.
var logFormatCalls = map[string]struct{ base, sprint string }{
	"Print":   {"Print", "Sprint"},
	"Printf":  {"Print", "Sprintf"},
	"Println": {"Print", "Sprintln"},
	"Fatal":   {"Fatal", "Sprint"},
	"Fatalf":  {"Fatal", "Sprintf"},
	"Fatalln": {"Fatal", "Sprintln"},
	"Panic":   {"Panic", "Sprint"},
	"Panicf":  {"Panic", "Sprintf"},
	"Panicln": {"Panic", "Sprintln"},
}

// rewriteLogFormatCalls returns files with the print calls of log written
// as above, and their type information. ok is false when there is nothing
// to rewrite or the result does not type-check.
func rewriteLogFormatCalls(pkgPath string, files []*ast.File, fset *token.FileSet, info *types.Info, imp types.Importer) ([]*ast.File, *TypeInfo, bool) {
	if info == nil || fset == nil || len(files) == 0 {
		return nil, nil, false
	}
	out := append([]*ast.File(nil), files...)
	changed := false
	for i, file := range files {
		calls := logFormatCallsIn(file, info)
		if len(calls) == 0 {
			continue
		}
		fmtName, addImport := logFormatFmtName(file)
		var copier astCopier
		copier.rewrite = func(e ast.Expr) (ast.Expr, bool) {
			call, ok := e.(*ast.CallExpr)
			if !ok {
				return nil, false
			}
			names, ok := calls[call]
			if !ok {
				return nil, false
			}
			args := make([]ast.Expr, len(call.Args))
			for j, arg := range call.Args {
				args[j] = copier.copyNode(arg).(ast.Expr)
			}
			sel := call.Fun.(*ast.SelectorExpr)
			format := &ast.CallExpr{
				Fun: &ast.SelectorExpr{
					X:   &ast.Ident{NamePos: call.Lparen, Name: fmtName},
					Sel: &ast.Ident{NamePos: call.Lparen, Name: names.sprint},
				},
				Lparen:   call.Lparen,
				Args:     args,
				Ellipsis: call.Ellipsis,
				Rparen:   call.Rparen,
			}
			return &ast.CallExpr{
				Fun: &ast.SelectorExpr{
					X:   copier.copyNode(sel.X).(ast.Expr),
					Sel: &ast.Ident{NamePos: sel.Sel.NamePos, Name: names.base},
				},
				Lparen: call.Lparen,
				Args:   []ast.Expr{format},
				Rparen: call.Rparen,
			}, true
		}
		rewritten := copier.copyNode(file).(*ast.File)
		if addImport {
			spec := &ast.ImportSpec{Path: &ast.BasicLit{Kind: token.STRING, Value: strconv.Quote("fmt")}}
			if fmtName != "fmt" {
				spec.Name = ast.NewIdent(fmtName)
			}
			rewritten.Decls = append([]ast.Decl{&ast.GenDecl{Tok: token.IMPORT, Specs: []ast.Spec{spec}}}, rewritten.Decls...)
		}
		var printed bytes.Buffer
		cfg := printer.Config{Mode: printer.UseSpaces | printer.TabIndent, Tabwidth: 8}
		if err := cfg.Fprint(&printed, fset, rewritten); err != nil {
			logFormatDebugf("printing the rewrite: %v", err)
			return nil, nil, false
		}
		name := fset.Position(file.Package).Filename
		parsed, err := parser.ParseFile(fset, name, printed.Bytes(), parser.SkipObjectResolution|parser.ParseComments)
		if err != nil {
			logFormatDebugf("parsing the rewrite of %s: %v", name, err)
			return nil, nil, false
		}
		out[i] = parsed
		changed = true
	}
	if !changed {
		return nil, nil, false
	}
	ti, err := NewTypeInfoWithImporter(pkgPath, out, fset, imp)
	if err != nil || ti == nil {
		logFormatDebugf("the rewrite does not type-check: %v", err)
		return nil, nil, false
	}
	return out, ti, true
}

// logFormatCallsIn returns the calls in file of a print function of log,
// or of the method of *log.Logger, that the rewrite writes anew.
func logFormatCallsIn(file *ast.File, info *types.Info) map[*ast.CallExpr]struct{ base, sprint string } {
	calls := map[*ast.CallExpr]struct{ base, sprint string }{}
	ast.Inspect(file, func(n ast.Node) bool {
		call, ok := n.(*ast.CallExpr)
		if !ok {
			return true
		}
		sel, ok := call.Fun.(*ast.SelectorExpr)
		if !ok {
			return true
		}
		fn, ok := info.Uses[sel.Sel].(*types.Func)
		if !ok || fn.Pkg() == nil || fn.Pkg().Path() != "log" {
			return true
		}
		names, ok := logFormatCalls[fn.Name()]
		if !ok {
			return true
		}
		if names.base == fn.Name() && len(call.Args) == 1 && !call.Ellipsis.IsValid() {
			if basic, ok := info.TypeOf(call.Args[0]).(*types.Basic); ok && basic.Info()&types.IsString != 0 {
				return true
			}
		}
		calls[call] = names
		return true
	})
	return calls
}

// logFormatFmtName returns the name file reaches fmt by, and whether an
// import of fmt is to be added under it: the name of the file's own import
// of fmt, or fmt when no identifier of the file is named fmt.
func logFormatFmtName(file *ast.File) (string, bool) {
	for _, spec := range file.Imports {
		if spec.Path == nil || spec.Path.Value != strconv.Quote("fmt") {
			continue
		}
		if spec.Name == nil {
			return "fmt", false
		}
		if spec.Name.Name != "_" && spec.Name.Name != "." {
			return spec.Name.Name, false
		}
	}
	taken := false
	ast.Inspect(file, func(n ast.Node) bool {
		if id, ok := n.(*ast.Ident); ok && id.Name == "fmt" {
			taken = true
		}
		return !taken
	})
	if taken {
		return "__go2rust_fmt", true
	}
	return "fmt", true
}
