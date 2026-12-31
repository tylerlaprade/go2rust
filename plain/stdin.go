package plain

import (
	"go/ast"
	"go/constant"
	"go/token"
	"go/types"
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
	obj := j.TypesInfo.Uses[s.Sel]
	return obj != nil && obj.Pkg() != nil && obj.Pkg().Path() == "os" && obj.Parent() == obj.Pkg().Scope() && obj.Name() == "Stdin"
}

func (j *judge) fillsFromInput(part *ast.SliceExpr) bool {
	c, ok := j.parents[part].(*ast.CallExpr)
	return ok && j.functionName(c) == "os.Read" && j.handles[c]
}

func (e *writer) readInput(c *ast.CallExpr) string {
	e.helpers["read_byte"] = readByte
	part := c.Args[0].(*ast.SliceExpr)
	at := "0"
	if part.Low != nil {
		at = e.index(part.Low)
	}
	return "read_byte(&mut " + e.expr(part.X) + "[" + at + "])"
}

const readByte = `
pub(super) fn read_byte(byte: &mut u8) {
    use std::fs::File;
    use std::io::{ErrorKind, IsTerminal, Read, stdin};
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

    let buffer = std::slice::from_mut(byte);
    if cfg!(windows) && INPUT.is_terminal() {
        let _ = stdin().read(buffer);
        return;
    }
    while let Err(error) = (&*INPUT).read(buffer) {
        match error.kind() {
            ErrorKind::Interrupted => {}
            ErrorKind::WouldBlock => sleep(Duration::from_millis(1)),
            _ => return,
        }
    }
}
`
