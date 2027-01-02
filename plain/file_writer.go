package plain

import (
	"go/ast"
	"go/token"
	"go/types"
	"maps"
	"slices"
)

var writesText = []string{"os.File.WriteString", "bufio.Writer.WriteString"}

type writerPlan struct {
	writers  map[types.Object]types.Object
	wrapped  map[types.Object]token.Pos
	flushes  map[types.Object]bool
	keptPath map[types.Object]string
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
	set := j.parents[c].(*ast.AssignStmt)
	block, ok := j.parents[set].(*ast.BlockStmt)
	j.flushes[w] = false
	if !ok || !j.functionBody(block) {
		return
	}
	next := slices.Index(block.List, ast.Stmt(set)) + 1
	if next == len(block.List) {
		return
	}
	d, ok := block.List[next].(*ast.DeferStmt)
	if ok && j.functionName(d.Call) == "bufio.Writer.Flush" && j.object(d.Call.Fun.(*ast.SelectorExpr).X) == w {
		j.flushes[w] = true
		j.handles[d] = true
	}
}

func (j *judge) settleWriters() {
	any := slices.Contains(slices.Collect(maps.Values(j.flushes)), true)
	for w, flushes := range j.flushes {
		if any && !flushes {
			j.no(w, "one writer is flushed at the end and another isn't")
		}
	}
}

func (e *writer) bufferedWriter(c *ast.CallExpr) string {
	e.helpers["writer"] = bufferedWriter
	if e.flushes[e.newLocal(c)] {
		e.helpers["writer"] += flushAtEnd
	}
	return "writer(" + e.expr(c.Args[0]).prefix("&").code + ")"
}

func (e *writer) flush(c *ast.CallExpr) string {
	e.importsWrite()
	return e.expr(c.Fun.(*ast.SelectorExpr).X).method("flush").code
}

func (e *writer) importsWrite() {
	if e.helpers["write"] == "" {
		e.helpers["write"] = "use std::io::Write;"
	}
}

const bufferedWriter = `
pub(super) fn writer(file: &std::fs::File) -> Writer<'_> {
    Writer { file, text: Vec::with_capacity(4096), error: None }
}

pub(super) struct Writer<'a> {
    file: &'a std::fs::File,
    text: Vec<u8>,
    error: Option<(std::io::ErrorKind, String)>,
}

impl Writer<'_> {
    fn result(&self) -> std::io::Result<()> {
        self.error.as_ref().map_or(Ok(()), |(kind, text)| Err(std::io::Error::new(*kind, text.clone())))
    }
}

impl std::io::Write for Writer<'_> {
    fn write(&mut self, text: &[u8]) -> std::io::Result<usize> {
        self.write_all(text).map(|()| text.len())
    }

    fn write_all(&mut self, text: &[u8]) -> std::io::Result<()> {
        self.result()?;
        let room = 4096 - self.text.len();
        if text.len() <= room {
            self.text.extend(text);
            return Ok(());
        }
        let now = if room == 4096 { text.len() } else { room };
        self.text.extend(&text[..now]);
        self.flush()?;
        self.write_all(&text[now..])
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.result()?;
        if let Err(error) = self.file.write_all(&self.text) {
            self.error = Some((error.kind(), error.to_string()));
        }
        self.text.clear();
        self.result()
    }
}
`

const flushAtEnd = `
impl Drop for Writer<'_> {
    fn drop(&mut self) {
        let _ = std::io::Write::flush(self);
    }
}
`
