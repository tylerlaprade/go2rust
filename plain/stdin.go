package plain

import (
	"go/ast"
	"go/constant"
	"go/token"
	"go/types"
	"strings"

	"golang.org/x/tools/go/packages"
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
	return ok && j.functionName(c) == "os.Read" && j.handles[c]
}

func (e *writer) readInput(c *ast.CallExpr) string {
	e.helpers["read_byte"] = readByte
	e.helpers["standard_input"] = standardInput
	part := c.Args[0].(*ast.SliceExpr)
	at := "0"
	if part.Low != nil {
		at = e.index(part.Low)
	}
	return "read_byte(&mut " + e.expr(part.X) + "[" + at + "])"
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
	if j.Types.Name() != "main" || j.inputReads() != 1 || !j.runsOnce(c, map[types.Object]bool{}) {
		j.no(c, "standard input is read in more than one place or more than once")
		return
	}
	from := c.Args[0].(*ast.SelectorExpr)
	j.handles[from], j.handles[from.X], j.handles[from.Sel] = true, true, true
	j.scanners[scanner] = nil
	j.scannedPaths[scanner] = from
}

func (j *judge) inputReads() int {
	n := 0
	packages.Visit([]*packages.Package{j.Package}, func(p *packages.Package) bool {
		return p == j.Package || j.local[p.PkgPath] != ""
	}, func(p *packages.Package) {
		if p != j.Package && j.local[p.PkgPath] == "" {
			return
		}
		for _, obj := range p.TypesInfo.Uses {
			if isStdin(obj) || obj.Pkg() != nil && obj.Pkg().Path() == "fmt" && strings.HasPrefix(obj.Name(), "Scan") {
				n++
			}
		}
	})
	return n
}

func (j *judge) runsOnce(at ast.Node, seen map[types.Object]bool) bool {
	for ; at != nil; at = j.parents[at] {
		switch d := at.(type) {
		case *ast.ForStmt, *ast.RangeStmt, *ast.FuncLit:
			return false
		case *ast.FuncDecl:
			fn := j.TypesInfo.Defs[d.Name]
			var uses []*ast.Ident
			for id, obj := range j.TypesInfo.Uses {
				if obj == fn {
					uses = append(uses, id)
				}
			}
			if d.Recv == nil && d.Name.Name == "main" {
				return len(uses) == 0
			}
			if len(uses) != 1 || seen[fn] {
				return false
			}
			if c, ok := j.parents[uses[0]].(*ast.CallExpr); !ok || c.Fun != uses[0] {
				return false
			}
			seen[fn] = true
			return j.runsOnce(uses[0], seen)
		}
	}
	return false
}
