package main

// Positions: the rules mark where each statement's Rust starts with its
// Go position (rules/positions.go). Here the marks become a table, one
// per Rust file, from the file's lines back to Go's functions and lines,
// and leave the Rust. The crate's root puts its tables in the section
// go_lines, where the runtime finds every crate's for runtime.Caller.
//
// A table is little-endian:
//
//	"GOL2"
//	u32 length, the Rust file: its crate's directory's name, /, its name
//	u32 length, the crate's Rust name
//	u32 length, the Go file's path
//	u32 count, then each function's name as u32 length and bytes, and
//	    the Rust item a function declared in the file is, likewise
//	    (empty for others: methods, literals, inits)
//	u32 count, then each file's name, which //line directives give
//	u32 count, then each run of lines: u32 first Rust line (from 1),
//	    u32 Go line, u16 function (0xffff: no Go function's), u16 file,
//	    u8 flags (1: the function's entry, before its first statement),
//	    u8 0, u16 0

import (
	"bytes"
	"encoding/binary"
	"fmt"
	"go/ast"
	"go/token"
	"path/filepath"
	"regexp"
	"strconv"
	"strings"

	"go2rust/rules"
)

// tableFormat names the tables' format: a crate written with another
// is written again (writeRust).
const tableFormat = "GOL2 keyed by crate directory, marks with U+0001\n"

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
	// The Rust item of each function declared at the package level, not a
	// method or an init, by its name: what a function value of it holds
	// the code of, for FuncForPC.
	rust map[string]string
}

func nameFuncs(pkgPath string, files []*ast.File) *goFuncs {
	// pkgPath is the package's path, or main for a command.
	g := &goFuncs{in: map[token.Pos]string{}, entry: map[token.Pos]string{}, rust: map[string]string{}}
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
				} else if d.Recv == nil && d.Type.TypeParams != nil {
					name += "[...]"
				} else if d.Recv != nil {
					name = recvName(d.Recv.List[0].Type) + "." + name
				}
				if d.Recv == nil && d.Name.Name != "init" {
					g.rust[pkgPath+"."+name] = rules.Ident(d.Name.Name)
					if pkgPath == "main" && d.Name.Name == "main" {
						// rules.objName's: Rust's main runs the program.
						g.rust[pkgPath+"."+name] = "main_go"
					}
				}
				g.body(d.Body, pkgPath+"."+name, ".func%d")
			case *ast.GenDecl:
				ast.Inspect(d, func(n ast.Node) bool {
					if lit, ok := n.(*ast.FuncLit); ok {
						lits++
						g.in[lit.Pos()] = pkgPath + ".init"
						g.body(lit.Body, fmt.Sprintf("%s.init.func%d", pkgPath, lits), ".%d")
						return false
					}
					return true
				})
			}
		}
	}
	return g
}

// body names a function's body name, its statements name's, and the
// literals in it name plus suffix (".func%d" in a declared function,
// ".%d" in a literal), numbered in order.
func (g *goFuncs) body(b *ast.BlockStmt, name, suffix string) {
	g.entry[b.Lbrace] = name
	// Where deferred calls run on a return.
	g.in[b.Rbrace] = name
	n := 0
	ast.Inspect(b, func(x ast.Node) bool {
		switch x := x.(type) {
		case *ast.FuncLit:
			n++
			g.in[x.Pos()] = name
			g.body(x.Body, name+fmt.Sprintf(suffix, n), ".%d")
			return false
		case ast.Stmt:
			if x != b {
				g.in[x.Pos()] = name
			}
		}
		return true
	})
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
	goMark   = regexp.MustCompile("/\\*\x01([PE])(\\d+)\\*/")
	lineMark = regexp.MustCompile("/\\*\x01(?:L(\\d+)F(\\d+)G(\\d+)(E?)|N)\\*/")
)

// fileLines is what a Rust file's table needs besides its lines: the Go
// file and the functions its marks name.
type fileLines struct {
	goFile string
	funcs  []string
	// Each function's Rust item, or "" (goFuncs.rust).
	rust []string
	// The files the Go lines are in: the Go file's, and others that
	// //line directives name.
	files []string
}

// lineMarks rewrites a file's position marks as Go lines and functions,
// which do not change from one run to the next as positions do.
func lineMarks(text string, fset *token.FileSet, g *goFuncs, goFile string) (string, *fileLines) {
	fl := &fileLines{goFile: goFile}
	index := map[string]int{}
	fileIndex := map[string]int{}
	out := goMark.ReplaceAllStringFunc(text, func(m string) string {
		sub := goMark.FindStringSubmatch(m)
		p, _ := strconv.Atoi(sub[2])
		pos := token.Pos(p)
		names := g.in
		if sub[1] == "E" {
			names = g.entry
		}
		name, ok := names[pos]
		if !ok {
			return "/*\x01N*/"
		}
		i, seen := index[name]
		if !seen {
			i = len(fl.funcs)
			index[name] = i
			fl.funcs = append(fl.funcs, name)
			fl.rust = append(fl.rust, g.rust[name])
		}
		entry := ""
		if sub[1] == "E" {
			entry = "E"
		}
		at := fset.Position(pos)
		file := lineFile(at.Filename, goFile)
		k, seen := fileIndex[file]
		if !seen {
			k = len(fl.files)
			fileIndex[file] = k
			fl.files = append(fl.files, file)
		}
		return fmt.Sprintf("/*\x01L%dF%dG%d%s*/", at.Line, i, k, entry)
	})
	return out, fl
}

// stripMarks takes the line marks out of a written Rust file, dropping
// the lines that held only marks, and makes the file's table.
func stripMarks(text, rustFile, crate string, fl *fileLines) (string, []byte) {
	type run struct {
		rust, goLine uint32
		fn, file     uint16
		flags        uint8
	}
	var runs []run
	cur := run{fn: 0xffff}
	var b strings.Builder
	line := uint32(0)
	for _, l := range strings.SplitAfter(text, "\n") {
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
				cur = run{fn: 0xffff}
				continue
			}
			goLine, _ := strconv.Atoi(m[1])
			fn, _ := strconv.Atoi(m[2])
			file, _ := strconv.Atoi(m[3])
			cur = run{goLine: uint32(goLine), fn: uint16(fn), file: uint16(file)}
			if m[4] == "E" {
				cur.flags = 1
			}
		}
		rest := lineMark.ReplaceAllString(l, "")
		if strings.TrimSpace(rest) == "" {
			// A line of marks only: what follows is theirs.
			if last := len(runs) - 1; last < 0 || runs[last].goLine != cur.goLine || runs[last].fn != cur.fn || runs[last].file != cur.file || runs[last].flags != cur.flags {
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
	var t bytes.Buffer
	t.WriteString("GOL2")
	str := func(s string) {
		binary.Write(&t, binary.LittleEndian, uint32(len(s)))
		t.WriteString(s)
	}
	str(rustFile)
	str(crate)
	str(fl.goFile)
	binary.Write(&t, binary.LittleEndian, uint32(len(fl.funcs)))
	for i, f := range fl.funcs {
		str(f)
		str(fl.rust[i])
	}
	binary.Write(&t, binary.LittleEndian, uint32(len(fl.files)))
	for _, f := range fl.files {
		str(f)
	}
	binary.Write(&t, binary.LittleEndian, uint32(len(runs)))
	for _, r := range runs {
		binary.Write(&t, binary.LittleEndian, r.rust)
		binary.Write(&t, binary.LittleEndian, r.goLine)
		binary.Write(&t, binary.LittleEndian, r.fn)
		binary.Write(&t, binary.LittleEndian, r.file)
		t.WriteByte(r.flags)
		t.WriteByte(0)
		binary.Write(&t, binary.LittleEndian, uint16(0))
	}
	return b.String(), t.Bytes()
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

// linesSection is the crate root's static that puts its files' tables
// in the section go_lines.
func linesSection(names []string) string {
	var inc []string
	for _, n := range names {
		inc = append(inc, fmt.Sprintf("include_bytes!(%q)", strings.TrimSuffix(n, ".rs")+".lines"))
	}
	return fmt.Sprintf("\n/// Where each line of this crate's Rust comes from in its Go, for\n/// runtime.Caller (gort::lines).\n#[used]\n#[link_section = \"go_lines\"]\nstatic GO_LINES: [&[u8]; %d] = [%s];\n", len(inc), strings.Join(inc, ", "))
}
