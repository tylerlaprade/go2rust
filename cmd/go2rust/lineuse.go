package main

import (
	"bytes"
	"go/ast"
	"go/constant"
	"go/types"
	"os"
	"path/filepath"

	"golang.org/x/tools/go/packages"
	"golang.org/x/tools/go/types/typeutil"

	"go2rust/rt"
	"go2rust/rules"
)

const withoutLines = " without lines"

var givesLines = map[string]bool{"Caller": true, "Callers": true, "CallersFrames": true, "FuncForPC": true, "Stack": true}

var asksForLinesWhenAsked = map[string]bool{
	"log.(*Logger).output":    true,
	"reflect.valueMethodName": true,
}

var checksKindsFirst = map[string]bool{"fmt": true, "internal/fmtsort": true}

func isIn(o types.Object, path string) bool { return o.Pkg() != nil && o.Pkg().Path() == path }

func declarationName(p *packages.Package, node ast.Node) string {
	name := ""
	switch node := node.(type) {
	case *ast.FuncDecl:
		name = node.Name.Name
		if node.Recv != nil {
			name = recvName(node.Recv.List[0].Type) + "." + name
		}
	case *ast.ValueSpec:
		name = node.Names[0].Name
	case *ast.TypeSpec:
		name = node.Name.Name
	}
	return p.PkgPath + "." + name
}

func (r *reachedSet) linesUsed(p *packages.Package, node ast.Node) {
	if rules.NativePackage(p.PkgPath) {
		return
	}
	plain := map[*ast.Ident]bool{}
	ast.Inspect(node, func(n ast.Node) bool {
		switch n := n.(type) {
		case *ast.CallExpr:
			if id := logFlagsWithoutLines(n, p.TypesInfo); id != nil {
				plain[id] = true
			}
		case *ast.Ident:
			o := p.TypesInfo.Uses[n]
			if o == nil {
				break
			}
			if name := declarationName(p, node); !plain[n] && !asksForLinesWhenAsked[name] && r.mayAskForLines(p.PkgPath, o) {
				r.lineUsers[name] = true
			}
		}
		return true
	})
}

func (r *reachedSet) mayAskForLines(from string, o types.Object) bool {
	return isIn(o, "runtime") && givesLines[o.Name()] ||
		setsLogFlags(o) && from != "log" ||
		isIn(o, "reflect") && from != "reflect" && !checksKindsFirst[from] && r.mayNameItsMethods(o)
}

func setsLogFlags(o types.Object) bool {
	f, ok := o.(*types.Func)
	return ok && isIn(f, "log") && (f.Name() == "New" || f.Name() == "SetFlags")
}

func logFlagsWithoutLines(call *ast.CallExpr, info *types.Info) *ast.Ident {
	f := typeutil.StaticCallee(info, call)
	if f == nil || !setsLogFlags(f) || len(call.Args) != f.Signature().Params().Len() {
		return nil
	}
	flags := info.Types[call.Args[len(call.Args)-1]].Value
	if flags == nil {
		return nil
	}
	value, exact := constant.Int64Val(flags)
	for _, name := range []string{"Llongfile", "Lshortfile"} {
		bit, _ := constant.Int64Val(f.Pkg().Scope().Lookup(name).(*types.Const).Val())
		if !exact || value&bit != 0 {
			return nil
		}
	}
	switch fun := ast.Unparen(call.Fun).(type) {
	case *ast.Ident:
		return fun
	case *ast.SelectorExpr:
		return fun.Sel
	}
	return nil
}

func (r *reachedSet) mayNameItsMethods(o types.Object) bool {
	if r.namesMethods == nil {
		r.namesMethods = r.reaching("reflect", "valueMethodName")
	}
	if r.namesMethods[o.Name()] {
		return true
	}
	if name, ok := o.(*types.TypeName); ok {
		return name.Name() == "Value"
	}
	return aValue.MatchString(types.TypeString(o.Type(), nil))
}

func (r *reachedSet) reaching(path, name string) map[string]bool {
	users := map[string][]string{}
	for o, d := range r.declarations {
		if o == nil || d.pkg.PkgPath != path {
			continue
		}
		ast.Inspect(d.node, func(n ast.Node) bool {
			if id, ok := n.(*ast.Ident); ok {
				if used := d.pkg.TypesInfo.Uses[id]; used != nil && isIn(used, path) {
					users[used.Name()] = append(users[used.Name()], o.Name())
				}
			}
			return true
		})
	}
	reaching := map[string]bool{}
	next := []string{name}
	for len(next) > 0 {
		name := next[len(next)-1]
		next = next[:len(next)-1]
		if !reaching[name] {
			reaching[name] = true
			next = append(next, users[name]...)
		}
	}
	return reaching
}

func (r *reachedSet) usesLines() bool {
	return len(r.lineUsers) > 0 || r.packages["log"] != nil && len(r.calledByName["SetFlags"]) > 0
}

func keysWithoutLines(keys map[string]string) {
	for path, key := range keys {
		if key != "" {
			keys[path] = key + withoutLines
		}
	}
}

func leaveOutLines(runtime string) error {
	for _, name := range []string{"lines", "positions", filepath.Join("src", "lines")} {
		if err := os.RemoveAll(filepath.Join(runtime, name)); err != nil {
			return err
		}
	}
	manifest := filepath.Join(runtime, "Cargo.toml")
	text, err := os.ReadFile(manifest)
	if err != nil {
		return err
	}
	if err := os.WriteFile(manifest, bytes.Replace(text, []byte("gort-lines = { path = \"lines\" }\n"), nil, 1), 0o644); err != nil {
		return err
	}
	for name, in := range map[string]string{"build_lines.rs": ".", "lines.rs": "src"} {
		text, err := rt.WithoutLines.ReadFile("without_lines/" + name)
		if err != nil {
			return err
		}
		if err := os.WriteFile(filepath.Join(runtime, in, name), text, 0o644); err != nil {
			return err
		}
	}
	return nil
}
