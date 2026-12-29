package main

// Positions: the rules mark where each statement's Rust starts with its
// Go position (rules/positions.go). Here the marks become a table, one
// per Rust file, from the file's lines back to Go's functions and lines,
// and leave the Rust. The crate's root puts its tables in the section
// go_lines, where the runtime finds every crate's for runtime.Caller.
//
// A table is little-endian:
//
//	"GOL5"
//	u64 FNV-1a hash of the Rust file's text without its carriage returns
//	u32 length, the crate's Rust name
//	u32 length, the Go file's path
//	u32 count, then each function's name as u32 length and bytes, and
//	    the Rust item a function declared in the file is, likewise
//	    (empty for others: methods, literals, inits)
//	u32 count, then each file's name, which //line directives give
//	u32 count, then each run of lines: u32 first Rust line (from 1),
//	    u32 Go line, u16 function (0xffff: no Go function's), u16 file,
//	    u8 flags (1: the function's entry, before its first statement),
//	    u8 0, u16 first column (0: the line's start; 0xffff: the line as
//	    a whole, of which it isn't known where in it a call is)

import (
	"bytes"
	"encoding/binary"
	"fmt"
	"go/ast"
	"go/token"
	"go/types"
	"hash/fnv"
	"path/filepath"
	"regexp"
	"strconv"
	"strings"

	"go2rust/facts"
	"go2rust/rules"
)

// tableFormat names the tables' format: a crate written with another
// is written again (writeRust).
const tableFormat = "GOL5 keyed by a hash of the Rust, slash paths, 8-byte alignment, marks with U+0001, Rust indented by its brackets\n"

// goFuncs names a package's functions as gc names their code: main.f,
// main.T.M, main.(*T).M, main.F[...], main.init.0, main.f.func1,
// main.f.func1.1, and main.init.func1 for a literal in a package
// variable's initializer.
type goFuncs struct {
	// The function each statement and each function literal is in, by
	// the statement's or the literal's position.
	in map[token.Pos]string
	// Each function, by its body's opening brace.
	entry map[token.Pos]string
	// The name a deferred call and recover know each function by
	// (rules.frameName), by its body's opening brace.
	frame map[token.Pos]string
	// The Rust item of each function declared at the package level, not a
	// method or an init, by its name: what a function value of it holds
	// the code of, for FuncForPC.
	rust           map[string]string
	initializer    string
	lineAt         map[token.Pos]token.Pos
	takesArguments map[string]bool
}

type funcNamer struct {
	*goFuncs
	info *types.Info
	// The declared function whose body is being named, as gc and as
	// go/types name it.
	declared, fullName string
}

func nameFuncs(pkgPath, pkgName string, files []*ast.File, info *types.Info) *goFuncs {
	// pkgPath is the package's path as gc's linker has it (symbolPrefix),
	// or main for a command.
	g := funcNamer{goFuncs: &goFuncs{in: map[token.Pos]string{}, entry: map[token.Pos]string{}, frame: map[token.Pos]string{}, rust: map[string]string{}, initializer: pkgPath + ".init", lineAt: map[token.Pos]token.Pos{}, takesArguments: map[string]bool{}}, info: info}
	inits, lits := 0, 0
	for _, f := range files {
		for _, d := range f.Decls {
			switch d := d.(type) {
			case *ast.FuncDecl:
				if d.Body == nil {
					continue
				}
				name := d.Name.Name
				if d.Recv == nil && name == "init" {
					name = fmt.Sprintf("init.%d", inits)
					inits++
				}
				if d.Type.TypeParams != nil {
					name += "[...]"
				}
				if d.Recv != nil {
					name = recvName(d.Recv.List[0].Type) + "." + name
				}
				if d.Recv == nil && d.Name.Name != "init" {
					g.rust[pkgPath+"."+name] = rules.Ident(d.Name.Name)
					if pkgName == "main" && d.Name.Name == "main" {
						// rules.objName's: Rust's main runs the program.
						g.rust[pkgPath+"."+name] = "main_go"
					}
				}
				g.takesArguments[pkgPath+"."+name] = d.Recv != nil || d.Type.Params.NumFields() > 0
				g.declared, g.fullName = pkgPath+"."+name, info.Defs[d.Name].(*types.Func).FullName()
				if d.Recv == nil && d.Name.Name == "init" {
					g.fullName = g.declared
				}
				g.body(d.Body, g.declared, ".func%d")
			case *ast.GenDecl:
				ast.Inspect(d, func(n ast.Node) bool {
					if lit, ok := n.(*ast.FuncLit); ok {
						lits++
						g.in[lit.Pos()] = pkgPath + ".init"
						name := fmt.Sprintf("%s.init.func%d", pkgPath, lits)
						g.takesArguments[name] = lit.Type.Params.NumFields() > 0
						g.declared, g.fullName = name, name
						g.body(lit.Body, name, ".%d")
						return false
					}
					return true
				})
			}
		}
	}
	return g.goFuncs
}

func printsArguments(function string, parameters int) bool {
	takenForTheDictionary := 0
	if strings.Contains(function, "[") {
		takenForTheDictionary = 1
	}
	return parameters > takenForTheDictionary
}

// symbolPrefix is a package's path in the names of its functions, as gc
// escapes it (cmd/internal/objabi.PathToPrefix).
func symbolPrefix(path string) string {
	last := strings.LastIndexByte(path, '/')
	var b strings.Builder
	for i := range len(path) {
		c := path[i]
		if c <= ' ' || c == '.' && i > last || c == '%' || c == '"' || c >= 0x7F {
			fmt.Fprintf(&b, "%%%02x", c)
			continue
		}
		b.WriteByte(c)
	}
	return b.String()
}

// literalForMethod reports a method value or method expression that gc
// writes a function literal for, in place of a function of the method's
// own: of a method with type arguments, or of a type that depends on the
// type parameters of the function it is in.
func literalForMethod(sel *types.Selection) bool {
	m := sel.Obj().(*types.Func)
	if m.Origin().Signature().TypeParams().Len() > 0 {
		return true
	}
	if sel.Kind() == types.MethodExpr {
		return !types.IsInterface(sel.Recv()) && facts.HasTypeParam(sel.Recv())
	}
	receiver := m.Signature().Recv().Type()
	if _, ok := types.Unalias(sel.Recv()).(*types.TypeParam); ok {
		return true
	}
	return !types.IsInterface(receiver) && facts.HasTypeParam(receiver)
}

// literalForFunc reports a generic function used as a value whose type
// arguments depend on the type parameters of the function it is in: gc
// writes a function literal for it too.
func literalForFunc(info *types.Info, x ast.Expr) bool {
	id := functionNamed(info, x)
	if id == nil {
		return false
	}
	args := info.Instances[id].TypeArgs
	for i := range args.Len() {
		if facts.HasTypeParam(args.At(i)) {
			return true
		}
	}
	return false
}

func wrappedByGc(info *types.Info, call *ast.CallExpr) bool {
	fun := ast.Unparen(call.Fun)
	if sel, ok := fun.(*ast.SelectorExpr); ok && info.Selections[sel] != nil && info.Selections[sel].Kind() == types.MethodVal {
		return true
	}
	if id := functionNamed(info, fun); id != nil && info.Instances[id].TypeArgs.Len() > 0 {
		return true
	}
	if info.Types[fun].IsBuiltin() {
		return true
	}
	sig, ok := info.TypeOf(fun).Underlying().(*types.Signature)
	return !ok || sig.Params().Len()+sig.Results().Len() > 0
}

func functionNamed(info *types.Info, x ast.Expr) *ast.Ident {
	switch x := ast.Unparen(x).(type) {
	case *ast.Ident:
		if _, ok := info.Uses[x].(*types.Func); ok {
			return x
		}
	case *ast.SelectorExpr:
		if info.Selections[x] == nil {
			return functionNamed(info, x.Sel)
		}
	case *ast.IndexExpr:
		return functionNamed(info, x.X)
	case *ast.IndexListExpr:
		return functionNamed(info, x.X)
	}
	return nil
}

// body names a function's body name, its statements name's, and the
// literals in it name plus suffix (".func%d" in a declared function,
// ".%d" in a literal), numbered in order.
func (g funcNamer) body(b *ast.BlockStmt, name, suffix string) {
	g.entry[b.Lbrace] = name
	g.frame[b.Lbrace] = g.fullName + strings.TrimPrefix(name, g.declared)
	// Where deferred calls run on a return.
	g.in[b.Rbrace] = name
	n, ranges, wrappers := 0, 0, 0
	wrap := func(call *ast.CallExpr, kind string) {
		if wrappedByGc(g.info, call) {
			wrappers++
			g.in[call.Pos()] = fmt.Sprintf("%s.%s%d", name, kind, wrappers)
		}
	}
	called := map[ast.Expr]bool{}
	var visit func(ast.Node) bool
	var statements []ast.Node
	visit = func(x ast.Node) bool {
		if x == nil {
			statements = statements[:len(statements)-1]
			return false
		}
		statement := x
		if _, ok := x.(ast.Stmt); !ok {
			statement = statements[len(statements)-1]
		}
		if fun, ok := x.(ast.Expr); ok && literalForFunc(g.info, fun) {
			if paren, ok := fun.(*ast.ParenExpr); ok {
				fun = ast.Unparen(paren)
			}
			if !called[fun] {
				n++
			}
			return false
		}
		switch x := x.(type) {
		case *ast.CallExpr:
			called[ast.Unparen(x.Fun)] = true
		case *ast.IndexExpr:
			called[ast.Unparen(x.X)] = called[x]
		case *ast.IndexListExpr:
			called[ast.Unparen(x.X)] = called[x]
		case *ast.SelectorExpr:
			sel := g.info.Selections[x]
			if sel == nil || sel.Kind() == types.FieldVal || sel.Kind() == types.MethodVal && called[x] || !literalForMethod(sel) {
				break
			}
			ast.Inspect(x.X, visit)
			n++
			return false
		case *ast.FuncLit:
			n++
			g.in[x.Pos()] = name
			g.lineAt[x.Pos()] = statementLine(statement)
			literal := name + fmt.Sprintf(suffix, n)
			g.takesArguments[literal] = printsArguments(literal, x.Type.Params.NumFields())
			g.body(x.Body, literal, ".%d")
			return false
		case *ast.RangeStmt:
			g.in[x.Pos()] = name
			if rules.RangesOverFunc(g.info, x) {
				ast.Inspect(x.X, visit)
				ranges++
				body := fmt.Sprintf("%s-range%d", name, ranges)
				g.takesArguments[body] = printsArguments(body, rules.YieldedValues(g.info, x))
				g.body(x.Body, body, ".%d")
				g.in[x.Body.Rbrace] = name
				return false
			}
		case *ast.ValueSpec:
			g.in[x.Pos()] = name
		case ast.Stmt:
			if x != b {
				g.in[x.Pos()] = name
				g.lineAt[x.Pos()] = statementLine(x)
			}
			switch x := x.(type) {
			case *ast.DeferStmt:
				wrap(x.Call, "deferwrap")
			case *ast.GoStmt:
				wrap(x.Call, "gowrap")
			}
		}
		statements = append(statements, statement)
		return true
	}
	ast.Inspect(b, visit)
}

func statementLine(s ast.Node) token.Pos {
	switch s := s.(type) {
	case *ast.AssignStmt:
		return s.TokPos
	case *ast.IncDecStmt:
		return s.TokPos
	case *ast.SendStmt:
		return s.Arrow
	}
	return s.Pos()
}

// recvName is a method's receiver type as gc names it: T, (*T),
// T[...], (*T[...]).
func recvName(t ast.Expr) string {
	ptr := false
	if s, ok := t.(*ast.StarExpr); ok {
		ptr, t = true, s.X
	}
	if p, ok := t.(*ast.ParenExpr); ok {
		return recvName(p.X)
	}
	name := ""
	switch x := t.(type) {
	case *ast.Ident:
		name = x.Name
	case *ast.IndexExpr:
		name = x.X.(*ast.Ident).Name + "[...]"
	case *ast.IndexListExpr:
		name = x.X.(*ast.Ident).Name + "[...]"
	}
	if ptr {
		return "(*" + name + ")"
	}
	return name
}

var (
	goMark   = regexp.MustCompile("/\\*\x01([PEN<>{}])(\\d*)((?:,\\d+)*)\\*/")
	nameMark = regexp.MustCompile("\x01A(\\d+)\x01")
	lineMark = regexp.MustCompile("/\\*\x01(?:L(\\d+)F(\\d+)G(\\d+)(E?)|N)\\*/")
)

// fileLines is what a Rust file's table needs besides its lines: the Go
// file and the functions its marks name.
type fileLines struct {
	goFile string
	funcs  []string
	// Each function's Rust item, or "" (goFuncs.rust).
	rust           []string
	takesArguments []bool
	// The files the Go lines are in: the Go file's, and others that
	// //line directives name.
	files []string
}

// lineMarks rewrites a file's position marks as Go lines and functions,
// which do not change from one run to the next as positions do.
func lineMarks(text string, fset *token.FileSet, g *goFuncs, fl *fileLines) string {
	text = nameMark.ReplaceAllStringFunc(text, func(m string) string {
		return g.frame[token.Pos(atoi(nameMark.FindStringSubmatch(m)[1]))]
	})
	p := placer{placing: placing{statement: nowhere}}
	return goMark.ReplaceAllStringFunc(text, func(m string) string {
		sub := goMark.FindStringSubmatch(m)
		n, _ := strconv.Atoi(sub[2])
		pos := token.Pos(n)
		names := g.in
		switch sub[1] {
		case "<":
			at := g.expressionPlace(fset, pos, p.now(), fl)
			for _, step := range strings.FieldsFunc(sub[3], func(c rune) bool { return c == ',' }) {
				if g.expressionPlace(fset, token.Pos(atoi(step)), p.now(), fl) != at {
					at.line = 0
				}
			}
			kept := p.keep(at != p.now())
			p.open(at)
			if !kept {
				return ""
			}
			return at.in("<")
		case "{":
			kept := p.keep(len(p.expressions) > 0)
			p.enterLiteral()
			if !kept {
				return ""
			}
			return m
		case ">", "}":
			if sub[1] == ">" {
				p.close()
			} else {
				p.leaveLiteral()
			}
			if !p.wasKept() {
				return ""
			}
			return m
		case "E":
			names = g.entry
		}
		name, ok := names[pos]
		if !ok {
			p.statement = nowhere
			return "/*\x01N*/"
		}
		entry := ""
		if sub[1] == "E" {
			entry = "E"
		}
		at := fset.Position(pos)
		if line, ok := g.lineAt[pos]; ok && sub[1] == "P" {
			at = fset.Position(line)
		}
		p.statement = place{line: uint32(at.Line), fn: fl.function(name, g.rust[name], g.takesArguments[name]), file: fl.file(lineFile(at.Filename, fl.goFile))}
		return strings.TrimSuffix(p.statement.in(""), "*/") + entry + "*/"
	})
}

type goRun struct {
	rust   uint32
	column uint16
	place
	flags uint8
}

// stripMarks takes the line marks out of a written Rust file, dropping
// the lines that held only marks, and makes the file's table.
func stripMarks(text, crate string, fl *fileLines, placed []word) (string, []byte, error) {
	var runs []goRun
	cur := goRun{place: nowhere}
	var b strings.Builder
	line := uint32(0)
	for _, l := range strings.SplitAfter(onOwnLines(text), "\n") {
		if l == "" {
			continue
		}
		ms := lineMark.FindAllStringSubmatch(l, -1)
		if len(ms) == 0 {
			b.WriteString(l)
			line++
			continue
		}
		for _, m := range ms {
			if m[1] == "" {
				cur = goRun{place: nowhere}
				continue
			}
			goLine, _ := strconv.Atoi(m[1])
			fn, _ := strconv.Atoi(m[2])
			file, _ := strconv.Atoi(m[3])
			cur = goRun{place: place{line: uint32(goLine), fn: uint16(fn), file: uint16(file)}}
			if m[4] == "E" {
				cur.flags = 1
			}
		}
		rest := lineMark.ReplaceAllString(l, "")
		if strings.TrimSpace(rest) == "" {
			// A line of marks only: what follows is theirs.
			if last := len(runs) - 1; last < 0 || runs[last].place != cur.place || runs[last].flags != cur.flags {
				cur.rust = line + 1
				runs = append(runs, cur)
			}
			continue
		}
		// Marks beside code: rustfmt keeps a comment at the end of the
		// line before; the line is the new run's.
		rest = strings.TrimRight(strings.TrimSuffix(rest, "\n"), " \t") + "\n"
		b.WriteString(rest)
		line++
		cur.rust = line
		runs = append(runs, cur)
	}
	runs, err := placeWords(b.String(), runs, placed)
	var t bytes.Buffer
	t.WriteString("GOL5")
	rust := fnv.New64a()
	rust.Write(bytes.ReplaceAll([]byte(b.String()), []byte("\r"), nil))
	binary.Write(&t, binary.LittleEndian, rust.Sum64())
	str := func(s string) {
		binary.Write(&t, binary.LittleEndian, uint32(len(s)))
		t.WriteString(s)
	}
	str(crate)
	str(filepath.ToSlash(fl.goFile))
	binary.Write(&t, binary.LittleEndian, uint32(len(fl.funcs)))
	for i, f := range fl.funcs {
		str(f)
		str(fl.rust[i])
		takes := byte(0)
		if fl.takesArguments[i] {
			takes = 1
		}
		t.WriteByte(takes)
	}
	binary.Write(&t, binary.LittleEndian, uint32(len(fl.files)))
	for _, f := range fl.files {
		str(filepath.ToSlash(f))
	}
	binary.Write(&t, binary.LittleEndian, uint32(len(runs)))
	for _, r := range runs {
		binary.Write(&t, binary.LittleEndian, r.rust)
		binary.Write(&t, binary.LittleEndian, r.line)
		binary.Write(&t, binary.LittleEndian, r.fn)
		binary.Write(&t, binary.LittleEndian, r.file)
		t.WriteByte(r.flags)
		t.WriteByte(0)
		binary.Write(&t, binary.LittleEndian, r.column)
	}
	for t.Len()%8 != 0 {
		t.WriteByte(0)
	}
	return b.String(), t.Bytes(), err
}

// lineFile is the file a position is in as gc names it: the Go file,
// or the file a //line directive names, as written ("??" for none), where
// go/scanner joins a relative name to the Go file's directory.
func lineFile(adjusted, goFile string) string {
	if adjusted == goFile {
		return goFile
	}
	if adjusted == "" {
		return "??"
	}
	if rel, ok := strings.CutPrefix(adjusted, filepath.Dir(goFile)+string(filepath.Separator)); ok {
		return rel
	}
	return adjusted
}

func linesSection(names []string, elsewhere map[string]string) string {
	var inc []string
	for _, n := range names {
		module := strings.TrimSuffix(n, ".rs")
		of := ""
		if path, ok := elsewhere[module]; ok {
			of = fmt.Sprintf(" of %q", path)
		}
		inc = append(inc, fmt.Sprintf("    %q%s,\n", module+".lines", of))
	}
	return fmt.Sprintf("\n// Where each line of this crate's Rust comes from in its Go, for\n// runtime.Caller (gort::lines).\ngort::line_tables![\n%s];\n", strings.Join(inc, ""))
}
