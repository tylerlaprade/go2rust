package plain

import (
	"go/ast"
	"go/token"
	"go/types"
	"strings"
)

const makeCommand = "os/exec.Command"
const runCommand = "os/exec.Cmd.Run"

func (j *judge) commandList(c *ast.CallExpr, x ast.Expr) bool {
	return c.Ellipsis.IsValid() && j.functionName(c) == makeCommand && c.Args[1] == x
}

func (j *judge) commandStream(sel *ast.SelectorExpr, block *ast.BlockStmt) *ast.AssignStmt {
	set, ok := j.parents[sel].(*ast.AssignStmt)
	if !ok || set.Tok != token.ASSIGN || j.parents[set] != block || len(set.Lhs) != 1 || set.Lhs[0] != sel {
		return nil
	}
	from, ok := set.Rhs[0].(*ast.SelectorExpr)
	if !ok {
		return nil
	}
	obj := j.TypesInfo.Uses[from.Sel]
	if obj.Pkg() == nil || obj.Pkg().Path() != "os" || obj.Parent() != obj.Pkg().Scope() || obj.Name() != sel.Sel.Name {
		return nil
	}
	switch obj.Name() {
	case "Stdin", "Stdout", "Stderr":
		j.vanishes[set] = true
		return set
	}
	return nil
}

func (j *judge) commandRun(x ast.Expr) *ast.CallExpr {
	sel, ok := j.parents[x].(*ast.SelectorExpr)
	if !ok || sel.X != x {
		return nil
	}
	run, ok := j.parents[sel].(*ast.CallExpr)
	if !ok || run.Fun != sel || j.functionName(run) != runCommand {
		return nil
	}
	return run
}

func (j *judge) planCommand(c *ast.CallExpr) {
	if len(c.Args) == 1 {
		if _, tuple := j.TypesInfo.TypeOf(c.Args[0]).(*types.Tuple); tuple {
			j.no(c, "one call supplies several command arguments")
			return
		}
	}
	for _, arg := range c.Args {
		if j.isArgIndex(arg) {
			j.paths[arg.(*ast.IndexExpr).X] = true
		}
	}
	if c.Ellipsis.IsValid() {
		args := c.Args[1]
		if j.isArgList(args) {
			j.paths[args] = true
		} else if part, ok := args.(*ast.SliceExpr); ok && j.isArgList(part.X) && !part.Slice3 && part.High == nil && part.Low != nil {
			j.paths[part.X], j.handles[part.X], j.handles[part] = true, true, true
		} else if !j.TypesInfo.Types[args].IsNil() && !lineList(j.TypesInfo.TypeOf(args)) {
			j.no(args, "a command needs a list of strings")
		}
	}
	j.handles[c] = true
	if run := j.commandRun(c); run != nil {
		j.fileMethod(run)
		j.testsFailure(run)
		return
	}
	cmd := j.newLocal(c)
	set := j.parents[c]
	block, ok := j.parents[set].(*ast.BlockStmt)
	if cmd == nil || !ok {
		j.no(c, "a command needs its own local variable or an immediate Run")
		return
	}
	j.handles[set.(*ast.AssignStmt).Lhs[0]] = true
	var run *ast.CallExpr
	for _, id := range j.reader.uses[cmd] {
		if sel, ok := j.parents[id].(*ast.SelectorExpr); ok && j.commandStream(sel, block) != nil {
			if run != nil {
				j.no(sel, "a stream is set after the command runs")
			}
			if j.streams == nil {
				j.streams = map[*ast.CallExpr]map[string]bool{}
			}
			if j.streams[c] == nil {
				j.streams[c] = map[string]bool{}
			}
			j.streams[c][sel.Sel.Name] = true
			continue
		}
		next := j.commandRun(id)
		if next == nil || run != nil {
			j.no(c, "a command may only set standard streams and run once")
			return
		}
		for n := ast.Node(next); n != block; n = j.parents[n] {
			switch n.(type) {
			case *ast.ForStmt, *ast.RangeStmt, *ast.FuncLit, nil:
				j.no(next, "a command may run more than once")
				return
			}
		}
		run = next
	}
	if run == nil {
		j.no(c, "a command is created without running it")
		return
	}
	j.fileMethod(run)
	j.testsFailure(run)
}

func (e *writer) command(c *ast.CallExpr) string {
	process := e.library("process")
	start := process + "::Command::new(" + e.ref(c.Args[0]) + ")"
	var options strings.Builder
	for _, arg := range c.Args[1:] {
		if c.Ellipsis.IsValid() {
			part, sliced := arg.(*ast.SliceExpr)
			args := ""
			switch {
			case e.TypesInfo.Types[arg].IsNil():
				continue
			case e.isArgList(arg):
				args = e.library("env") + "::args_os()"
			case sliced && e.isArgList(part.X):
				low := part.Low
				if e.between(low, 0, 1) {
					args = e.library("env") + "::args_os().skip(" + e.index(low) + ")"
				} else {
					args = "&" + e.library("env") + "::args_os().collect::<Vec<_>>()[" + e.index(low) + "..]"
				}
			default:
				if list, ok := arg.(*ast.CompositeLit); ok && len(list.Elts) == 0 {
					continue
				}
				args = e.expr(arg).method("iter").code
			}
			options.WriteString(".args(" + args + ")")
		} else {
			options.WriteString(".arg(" + e.ref(arg) + ")")
		}
	}
	for _, stream := range []string{"Stdin", "Stdout", "Stderr"} {
		if !e.streams[c][stream] {
			options.WriteString("." + strings.ToLower(stream) + "(" + process + "::Stdio::null())")
		}
	}
	if cmd := e.newLocal(c); cmd != nil {
		name := e.name(cmd)
		if options.Len() == 0 {
			return "let mut " + name + " = " + start
		}
		return "let mut " + name + " = " + start + ";\n" + name + options.String()
	}
	return start + options.String()
}

func (e *writer) runCommand(c *ast.CallExpr) string {
	status := e.expr(c.Fun.(*ast.SelectorExpr).X).method("status").code
	if _, unused := e.parents[c].(*ast.ExprStmt); unused {
		return status
	}
	name := e.temp("status", "exit")
	defer delete(e.active, spelling(name))
	return status + ".and_then(|" + name + "| if " + name + ".success() { Ok(()) } else { Err(" + e.library("io") + "::Error::other(" + name + ".to_string())) })"
}
