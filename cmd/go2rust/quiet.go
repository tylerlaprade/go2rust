package main

import (
	"go/ast"
	"go/token"
	"go/types"
	"strings"

	"golang.org/x/tools/go/types/typeutil"
)

var startsQuietly = map[string]bool{
	"errors.New":                  true,
	"internal/godebug.New":        true,
	"internal/reflectlite.TypeOf": true,
	"os.Getwd":                    true,
	"os.NewFile":                  true,
	"os.errDeadlineExceeded":      true,
	"os.errNoDeadline":            true,
	"reflect.TypeFor":             true,
	"reflect.TypeOf":              true,
	"sync.OnceFunc":               true,
	"sync.OnceValue":              true,
	"sync.OnceValues":             true,
	"syscall.LazyDLL.NewProc":     true,
	"syscall.runtime_envs":        true,
}

func initServes(o types.Object) bool {
	switch o.Pkg().Path() {
	case "internal/godebug":
		return true
	case "os":
		return o.Name() == "Args"
	}
	return false
}

func initServesFew(path string) bool {
	switch path {
	case "internal/godebug", "os":
		return true
	}
	return false
}

var fileOpeners = map[string]bool{
	"accept": true, "accept4": true, "creat": true, "dup": true, "dup2": true, "dup3": true, "epollcreate": true, "epollcreate1": true,
	"eventfd": true, "fcntl": true, "forkexec": true, "inotifyinit": true, "inotifyinit1": true, "kqueue": true, "open": true, "openat": true,
	"pipe": true, "pipe2": true, "posixopenpt": true, "socket": true, "socketpair": true,
}

var systemCalls = map[string]bool{"syscall": true, "syscall6": true, "syscall9": true, "syscalln": true, "rawsyscall": true, "rawsyscall6": true}

func opensFiles(o types.Object, fromLibrary bool) bool {
	name := strings.ToLower(o.Name())
	switch o.Pkg().Path() {
	case "syscall", "internal/syscall/unix":
		return fileOpeners[name] || systemCalls[name] && !fromLibrary
	case "golang.org/x/sys/unix":
		return true
	}
	return false
}

func callsNewFile(e ast.Expr, info *types.Info) bool {
	call, ok := ast.Unparen(e).(*ast.CallExpr)
	if !ok {
		return false
	}
	f := typeutil.StaticCallee(info, call)
	return f != nil && f.Pkg() != nil && f.Pkg().Path() == "os" && f.Name() == "NewFile"
}

func quiet(e ast.Expr, info *types.Info) bool {
	if tv := info.Types[e]; tv.Value != nil || tv.IsType() || tv.IsNil() {
		return true
	}
	switch e := e.(type) {
	case *ast.Ident, *ast.FuncLit, *ast.BasicLit:
		return true
	case *ast.ParenExpr:
		return quiet(e.X, info)
	case *ast.CompositeLit:
		if m, ok := types.Unalias(info.TypeOf(e)).Underlying().(*types.Map); ok && !hashes(m.Key()) {
			return false
		}
		for _, x := range e.Elts {
			if kv, ok := x.(*ast.KeyValueExpr); ok {
				if _, field := types.Unalias(info.TypeOf(e)).Underlying().(*types.Struct); !field && !quiet(kv.Key, info) {
					return false
				}
				x = kv.Value
			}
			if !quiet(x, info) {
				return false
			}
		}
		return true
	case *ast.UnaryExpr:
		return e.Op != token.ARROW && quiet(e.X, info)
	case *ast.BinaryExpr:
		switch e.Op {
		case token.QUO, token.REM, token.SHL, token.SHR:
			return false
		case token.EQL, token.NEQ:
			if !hashes(info.TypeOf(e.X)) || !hashes(info.TypeOf(e.Y)) {
				return false
			}
		}
		return quiet(e.X, info) && quiet(e.Y, info)
	case *ast.SelectorExpr:
		if id, ok := e.X.(*ast.Ident); ok {
			if _, ok := info.Uses[id].(*types.PkgName); ok {
				return true
			}
		}
		s := info.Selections[e]
		return s != nil && s.Kind() == types.MethodExpr
	case *ast.CallExpr:
		return quietCall(e, info)
	}
	return false
}

func quietCall(e *ast.CallExpr, info *types.Info) bool {
	for _, a := range e.Args {
		if !quiet(a, info) {
			return false
		}
	}
	called := info.Types[e.Fun]
	if called.IsType() {
		_, slice := types.Unalias(info.TypeOf(e.Args[0])).Underlying().(*types.Slice)
		_, text := types.Unalias(called.Type).Underlying().(*types.Basic)
		return !slice || text
	}
	if called.IsBuiltin() {
		switch builtin := typeutil.Callee(info, e); builtin.Name() {
		case "new", "len", "cap", "min", "max", "complex", "real", "imag":
			return true
		case "make":
			for _, size := range e.Args[1:] {
				if info.Types[size].Value == nil {
					return false
				}
			}
			return true
		}
		return false
	}
	if elementOfPointer(e, info) {
		return true
	}
	f := typeutil.StaticCallee(info, e)
	if f == nil || f.Pkg() == nil {
		return false
	}
	name := f.Pkg().Path() + "." + f.Name()
	if receiver := f.Signature().Recv(); receiver != nil {
		of := receiver.Type()
		if p, ok := of.(*types.Pointer); ok {
			of = p.Elem()
		}
		name = types.TypeString(of, nil) + "." + f.Name()
		if on, ok := ast.Unparen(e.Fun).(*ast.SelectorExpr); !ok || !quiet(on.X, info) {
			return false
		}
	}
	return startsQuietly[name]
}

func elementOfPointer(e *ast.CallExpr, info *types.Info) bool {
	elem, ok := ast.Unparen(e.Fun).(*ast.SelectorExpr)
	if !ok || elem.Sel.Name != "Elem" || len(e.Args) > 0 {
		return false
	}
	of, ok := ast.Unparen(elem.X).(*ast.CallExpr)
	if !ok || len(of.Args) != 1 || !quietCall(of, info) {
		return false
	}
	f := typeutil.StaticCallee(info, of)
	if f == nil || f.Pkg() == nil || f.Name() != "TypeOf" || !describesTypes(f.Pkg().Path()) {
		return false
	}
	_, pointer := info.TypeOf(of.Args[0]).Underlying().(*types.Pointer)
	return pointer
}

func hashes(t types.Type) bool {
	switch t := types.Unalias(t).Underlying().(type) {
	case *types.Basic, *types.Pointer, *types.Chan:
		return true
	case *types.Array:
		return hashes(t.Elem())
	case *types.Struct:
		for f := range t.Fields() {
			if !hashes(f.Type()) {
				return false
			}
		}
		return true
	}
	return false
}
