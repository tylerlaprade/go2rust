package main

import (
	"go/ast"
	"go/build"
	"go/parser"
	"go/token"
	"path/filepath"
	"strconv"
	"sync"
)

var externalErrorSentinelCache = struct {
	sync.Mutex
	packages map[string]map[string]string
}{packages: make(map[string]map[string]string)}

// externalPackageSentinelErrorLiteral returns the Go string literal of a
// standard-library package variable declared as `var Name = errors.New("text")`
// or, in package errors, `var Name = New("text")`.
func externalPackageSentinelErrorLiteral(pkgPath, varName string) (string, bool) {
	if pkgPath == "" || varName == "" {
		return "", false
	}
	externalErrorSentinelCache.Lock()
	defer externalErrorSentinelCache.Unlock()
	cacheKey := build.Default.GOROOT + "\x00" + pkgPath
	literals, ok := externalErrorSentinelCache.packages[cacheKey]
	if !ok {
		literals = parseExternalPackageSentinelErrors(pkgPath)
		externalErrorSentinelCache.packages[cacheKey] = literals
	}
	literal, ok := literals[varName]
	return literal, ok
}

func parseExternalPackageSentinelErrors(pkgPath string) map[string]string {
	out := make(map[string]string)
	pkg, err := build.Default.Import(pkgPath, "", 0)
	if err != nil {
		return out
	}
	fset := token.NewFileSet()
	files := append(append([]string{}, pkg.GoFiles...), pkg.CgoFiles...)
	for _, name := range files {
		file, err := parser.ParseFile(fset, filepath.Join(pkg.Dir, name), nil, 0)
		if err != nil {
			continue
		}
		for _, decl := range file.Decls {
			gen, ok := decl.(*ast.GenDecl)
			if !ok || gen.Tok != token.VAR {
				continue
			}
			for _, spec := range gen.Specs {
				valueSpec, ok := spec.(*ast.ValueSpec)
				if !ok {
					continue
				}
				for i, ident := range valueSpec.Names {
					if i >= len(valueSpec.Values) {
						continue
					}
					if literal, ok := sentinelErrorLiteralFromExpr(valueSpec.Values[i], pkgPath); ok {
						out[ident.Name] = literal
					}
				}
			}
		}
	}
	return out
}

func sentinelErrorLiteralFromExpr(expr ast.Expr, pkgPath string) (string, bool) {
	call, ok := expr.(*ast.CallExpr)
	if !ok || len(call.Args) != 1 {
		return "", false
	}
	lit, ok := call.Args[0].(*ast.BasicLit)
	if !ok || lit.Kind != token.STRING {
		return "", false
	}
	if _, err := strconv.Unquote(lit.Value); err != nil {
		return "", false
	}
	switch fun := call.Fun.(type) {
	case *ast.Ident:
		if fun.Name == "New" && pkgPath == "errors" {
			return lit.Value, true
		}
	case *ast.SelectorExpr:
		ident, ok := fun.X.(*ast.Ident)
		if ok && ident.Name == "errors" && fun.Sel.Name == "New" {
			return lit.Value, true
		}
	}
	return "", false
}
