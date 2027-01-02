package plain

import (
	"go/ast"
	"go/token"
	"go/types"
)

var writesText = []string{"os.File.WriteString", "bufio.Writer.WriteString"}

type writerPlan struct {
	writers map[types.Object]types.Object
	wrapped map[types.Object]token.Pos
	flushes map[types.Object]bool
}

func (j *judge) newWriter(c *ast.CallExpr) {
	file, w := j.object(c.Args[0]), j.newLocal(c)
	if !j.created[file] || w == nil || j.wrapped[file] != 0 {
		j.no(c, "a writer needs its own new file and a local binding")
		return
	}
	j.handles[c.Args[0]] = true
	j.wrapped[file] = c.Pos()
	j.writers[w] = file
}

func (e *writer) bufferedWriter(c *ast.CallExpr) string {
	value := e.library("io") + "::BufWriter::with_capacity(4096, " + e.expr(c.Args[0]).prefix("&").code + ")"
	if e.flushes[e.newLocal(c)] {
		e.uses("RefCell")
		return "RefCell::new(" + value + ")"
	}
	return value
}

func (e *writer) outputBuffer(c *ast.CallExpr) rustExpr {
	x := c.Fun.(*ast.SelectorExpr).X
	out := e.expr(x)
	if e.flushes[e.object(x)] {
		return out.method("borrow_mut")
	}
	return out
}

func (e *writer) bufferResult(c *ast.CallExpr, call string) string {
	switch e.parents[c].(type) {
	case *ast.ExprStmt, *ast.DeferStmt:
		return call + ".unwrap()"
	}
	return call
}

func (e *writer) writeBuffered(c *ast.CallExpr) string {
	e.helpers["write_buffered"] = writeBuffered
	out := e.outputBuffer(c).prefix("&mut ").code
	text := e.asBytes(c.Args[0], asReference)
	return e.bufferResult(c, "write_buffered("+out+", "+text+")")
}

func (e *writer) flush(c *ast.CallExpr) string {
	e.importsWrite()
	return e.bufferResult(c, e.outputBuffer(c).method("flush").code)
}

func (e *writer) importsWrite() {
	if e.helpers["write"] == "" {
		e.helpers["write"] = "use std::io::Write;"
	}
}

const writeBuffered = `
pub(super) fn write_buffered(out: &mut std::io::BufWriter<&std::fs::File>, mut text: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    let room = out.capacity() - out.buffer().len();
    if !out.buffer().is_empty() && text.len() > room {
        let (first, rest) = text.split_at(room);
        out.write_all(first)?;
        out.flush()?;
        text = rest;
    }
    if text.len() == out.capacity() {
        out.write_all(&text[..1])?;
        text = &text[1..];
    }
    out.write_all(text)
}
`
