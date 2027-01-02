package plain

import (
	"go/ast"
	"go/constant"
	"go/token"
	"go/types"
	"strings"
)

func (j *judge) inputRead(c *ast.CallExpr) {
	method, ok := c.Fun.(*ast.SelectorExpr)
	if !ok || !j.isStandardInput(method.X) {
		return
	}
	part, ok := c.Args[0].(*ast.SliceExpr)
	if !ok || part.Slice3 {
		j.no(c, "standard input is read into something other than part of an array")
		return
	}
	v, _ := j.object(part.X).(*types.Var)
	if v == nil || v.Parent() == j.Types.Scope() || j.owners[v] || !isByteArray(v.Type()) {
		j.no(c, "standard input is read into something other than part of an array")
		return
	}
	if !j.oneByte(part) {
		j.no(c, "standard input is read more than one byte at a time")
		return
	}
	if _, alone := j.parents[c].(*ast.ExprStmt); !alone {
		j.no(c, "it asks how much was read")
		return
	}
	j.fileMethod(c)
	from := method.X.(*ast.SelectorExpr)
	j.handles[from.X] = true
	j.handles[from.Sel] = true
}

func (j *judge) oneByte(part *ast.SliceExpr) bool {
	if part.High == nil {
		return false
	}
	low, high := constant.MakeInt64(0), j.TypesInfo.Types[part.High].Value
	if part.Low != nil {
		low = j.TypesInfo.Types[part.Low].Value
	}
	if low != nil && high != nil {
		return constant.Compare(constant.BinaryOp(low, token.ADD, constant.MakeInt64(1)), token.EQL, high)
	}
	at := j.object(part.Low)
	if at == nil || j.TypesSizes.Sizeof(at.Type()) < 4 {
		return false
	}
	switch next := ast.Unparen(part.High).(type) {
	case *ast.BinaryExpr:
		step := j.TypesInfo.Types[next.Y].Value
		return next.Op == token.ADD && j.object(next.X) == at && step != nil && step.String() == "1"
	case *ast.UnaryExpr:
		flipped, ok := ast.Unparen(next.X).(*ast.UnaryExpr)
		return ok && next.Op == token.SUB && flipped.Op == token.XOR && j.object(flipped.X) == at
	}
	return false
}

func isByteArray(t types.Type) bool {
	list, ok := types.Unalias(t).(*types.Array)
	return ok && types.Identical(list.Elem(), types.Typ[types.Uint8])
}

func (j *judge) isStandardInput(x ast.Expr) bool {
	s, ok := x.(*ast.SelectorExpr)
	if !ok {
		return false
	}
	return isStdin(j.TypesInfo.Uses[s.Sel])
}

func isStdin(obj types.Object) bool {
	return obj != nil && obj.Pkg() != nil && obj.Pkg().Path() == "os" && obj.Parent() == obj.Pkg().Scope() && obj.Name() == "Stdin"
}

func (j *judge) fillsFromInput(part *ast.SliceExpr) bool {
	c, ok := j.parents[part].(*ast.CallExpr)
	return ok && j.functionName(c) == "os.File.Read" && j.handles[c]
}

func (e *writer) readInput(c *ast.CallExpr) string {
	e.helpers["read_byte"] = readByte
	e.helpers["standard_input"] = standardInput
	part := c.Args[0].(*ast.SliceExpr)
	at := "0"
	if part.Low != nil {
		at = e.index(part.Low)
	}
	return "read_byte(" + e.expr(part.X).at(at).prefix("&mut ").code + ")"
}

const readByte = `
pub(super) fn read_byte(byte: &mut u8) {
    use std::io::Read;
    let mut read = [0];
    if standard_input().read_exact(&mut read).is_ok() {
        *byte = read[0];
    }
}
`

const standardInput = `
pub(super) fn standard_input() -> impl std::io::Read {
    use std::fs::File;
    use std::io::{ErrorKind, IsTerminal, Read, Result, stdin};
    use std::sync::LazyLock;
    use std::thread::sleep;
    use std::time::Duration;

    static INPUT: LazyLock<File> = LazyLock::new(|| {
        let input = stdin();
        #[cfg(unix)]
        let input = std::os::fd::AsFd::as_fd(&input).try_clone_to_owned();
        #[cfg(windows)]
        let input = std::os::windows::io::AsHandle::as_handle(&input).try_clone_to_owned();
        input.expect("no standard input").into()
    });

    struct Input;

    impl Read for Input {
        fn read(&mut self, buffer: &mut [u8]) -> Result<usize> {
            if cfg!(windows) && INPUT.is_terminal() {
                return stdin().read(buffer);
            }
            loop {
                match (&*INPUT).read(buffer) {
                    Err(error) if error.kind() == ErrorKind::WouldBlock => {
                        sleep(Duration::from_millis(1))
                    }
                    read => return read,
                }
            }
        }
    }

    Input
}
`

func (j *judge) scansInput(c *ast.CallExpr) {
	scanner := j.newLocal(c)
	if scanner == nil {
		j.no(c, "a scanner needs its own open file and a local binding")
		return
	}
	if j.reader.inputReads() != 1 || !j.reader.runsOnce(j.Types, c, map[types.Object]bool{}) {
		j.no(c, "standard input is read in more than one place or more than once")
		return
	}
	from := c.Args[0].(*ast.SelectorExpr)
	j.handles[from], j.handles[from.X], j.handles[from.Sel] = true, true, true
	j.scanners[scanner] = nil
	j.scannedPaths[scanner] = from
}

func (l *lender) inputReads() int {
	n := 0
	for _, info := range l.info {
		for _, obj := range info.Uses {
			if isStdin(obj) || obj.Pkg() != nil && obj.Pkg().Path() == "fmt" && strings.HasPrefix(obj.Name(), "Scan") {
				n++
			}
		}
	}
	return n
}

func (l *lender) runsOnce(pkg *types.Package, at ast.Node, seen map[types.Object]bool) bool {
	for ; at != nil; at = l.parents[at] {
		switch d := at.(type) {
		case *ast.ForStmt, *ast.RangeStmt, *ast.FuncLit:
			return false
		case *ast.FuncDecl:
			fn := l.info[pkg].Defs[d.Name]
			if seen[fn] || d.Recv != nil {
				return false
			}
			seen[fn] = true
			var call *ast.CallExpr
			var caller *types.Package
			for other, info := range l.info {
				for id, obj := range info.Uses {
					if obj != fn {
						continue
					}
					var x ast.Expr = id
					if sel, ok := l.parents[id].(*ast.SelectorExpr); ok && sel.Sel == id {
						x = sel
					}
					c, ok := l.parents[x].(*ast.CallExpr)
					if !ok || c.Fun != x || call != nil {
						return false
					}
					call, caller = c, other
				}
			}
			if pkg.Name() == "main" && d.Name.Name == "main" {
				return call == nil
			}
			return call != nil && l.runsOnce(caller, call, seen)
		}
	}
	return false
}

func (j *judge) checkReadAll(c *ast.CallExpr) {
	set, branch := j.checkedFirst(c)
	if len(c.Args) != 1 || !j.isStandardInput(c.Args[0]) || j.reader.inputReads() != 1 || !j.reader.runsOnce(j.Types, c, map[types.Object]bool{}) {
		j.no(c, "io.ReadAll needs a single read of standard input")
		return
	}
	if set == nil {
		j.no(c, "the read error must be checked before using any input")
		return
	}
	from := c.Args[0].(*ast.SelectorExpr)
	j.handles[c], j.handles[from], j.handles[from.X], j.handles[from.Sel] = true, true, true, true
	j.reads[set] = branch
	j.data[branch.value] = true
	j.boxes.errors[branch.err] = true
}

func (e *writer) readAll(c *ast.CallExpr) string {
	e.helpers["standard_input"] = standardInput
	result, read := "std::io::Error", ""
	if e.reads[e.parents[c].(*ast.AssignStmt)].used {
		result, read = "String", `.map_err(|error| format!("read /dev/stdin: {}", message(&error)))`
		e.helpers["message"] = errorMessage
	}
	e.helpers["read_all"] = `
pub(super) fn read_all() -> Result<Vec<u8>, ` + result + `> {
    let mut bytes = Vec::new();
    std::io::Read::read_to_end(&mut standard_input(), &mut bytes)` + read + `?;
    Ok(bytes)
}
`
	return "read_all()"
}
