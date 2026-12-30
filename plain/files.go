package plain

import (
	"go/ast"
	"go/constant"
	"go/token"
	"go/types"
	"slices"
	"strings"
)

type filePlan struct {
	files      map[types.Object]bool
	scanners   map[types.Object]*ast.ForStmt
	usesText   bool
	handles    map[ast.Node]bool
	pathArgs   map[types.Object]bool
	pathErrors map[types.Object]bool
	byteText   map[types.Object]bool
}

func (j *judge) newLocal(x ast.Expr) *types.Var {
	set, ok := j.parents[x].(*ast.AssignStmt)
	if !ok || set.Tok != token.DEFINE || len(set.Lhs) != 1 || len(set.Rhs) != 1 {
		return nil
	}
	v, _ := j.TypesInfo.Defs[set.Lhs[0].(*ast.Ident)].(*types.Var)
	return v
}

func (j *judge) openResult(c *ast.CallExpr) {
	path := c.Args[0]
	if !j.isArgIndex(path) && !j.pathArgs[j.object(path)] {
		text := j.TypesInfo.Types[path].Value
		if text == nil || strings.IndexByte(constant.StringVal(text), 0) >= 0 {
			j.no(path, "the path may contain a zero byte")
		}
	}
	s, branch := j.checkedFirst(c)
	if s == nil {
		j.no(c, "the file and its error need a separate check")
		return
	}
	block := j.parents[s].(*ast.BlockStmt)
	fn, outer := j.parents[block].(*ast.FuncDecl)
	after := slices.Index(block.List, ast.Stmt(branch.test)) + 1
	if outer && fn.Body == block && after < len(block.List) {
		if closeFile, ok := block.List[after].(*ast.DeferStmt); ok && j.functionName(closeFile.Call) == "os.Close" {
			sel, ok := closeFile.Call.Fun.(*ast.SelectorExpr)
			if ok && j.object(sel.X) == branch.value {
				j.handles[closeFile] = true
				j.fileMethod(closeFile.Call)
				j.files[branch.value] = false
				j.reads[s] = branch
				if branch.used {
					j.pathErrors[branch.err] = true
				}
				return
			}
		}
	}
	j.no(c, "the file must close at function exit")
}

func (j *judge) fileMethod(c *ast.CallExpr) {
	sel := c.Fun.(*ast.SelectorExpr)
	j.handles[c] = true
	j.handles[sel] = true
	j.handles[sel.Sel] = true
	j.handles[sel.X] = true
}

func (j *judge) fileCall(c *ast.CallExpr) {
	switch j.functionName(c) {
	case "os.Open":
		j.openResult(c)
	case "bufio.NewScanner":
		handle := j.object(c.Args[0])
		used, ok := j.files[handle]
		scanner := j.newLocal(c)
		if !ok || used || scanner == nil {
			j.no(c, "a scanner needs its own open file and a local binding")
			return
		}
		j.files[handle] = true
		j.handles[c.Args[0]] = true
		j.scanners[scanner] = nil
	case "bufio.Scan", "bufio.Text":
		sel, ok := c.Fun.(*ast.SelectorExpr)
		if !ok || len(c.Args) != 0 {
			return
		}
		receiver := j.object(sel.X)
		loop, known := j.scanners[receiver]
		if !known {
			return
		}
		if j.functionName(c) == "bufio.Scan" {
			next, ok := j.parents[c].(*ast.ForStmt)
			if loop != nil || !ok || next.Cond != c {
				j.no(c, "a scanner advances outside its reading loop")
				return
			}
			j.scanners[receiver] = next
		} else if loop == nil || c.Pos() <= loop.Body.Pos() || c.End() >= loop.Body.End() {
			j.no(c, "a line is read outside its scanning loop")
			return
		}
		if j.functionName(c) == "bufio.Text" {
			j.usesText = true
		}
		j.fileMethod(c)
	}
}

func (j *judge) planFiles() {
	j.filePlan = filePlan{
		files:      map[types.Object]bool{},
		scanners:   map[types.Object]*ast.ForStmt{},
		handles:    map[ast.Node]bool{},
		pathArgs:   map[types.Object]bool{},
		pathErrors: map[types.Object]bool{},
		byteText:   map[types.Object]bool{},
	}
	for _, f := range j.Syntax {
		j.planReader(f)
		for n := range ast.Preorder(f) {
			switch x := n.(type) {
			case *ast.IndexExpr:
				if j.isArgList(x.X) {
					if v := j.newLocal(x); v != nil {
						j.pathArgs[v] = true
						j.paths[x.X] = true
					} else if call, ok := j.parents[x].(*ast.CallExpr); ok && j.functionName(call) == "os.Open" {
						j.paths[x.X] = true
					}
				}
			case *ast.CallExpr:
				j.fileCall(x)
			}
		}
	}
	for obj, loop := range j.scanners {
		if loop == nil {
			j.no(obj, "a scanner is created without a reading loop")
		}
	}
	if len(j.scanners) > 0 {
		j.planBytes()
	}
}

func (j *judge) fileUse(id *ast.Ident) bool {
	obj := j.TypesInfo.Defs[id]
	if _, known := j.files[obj]; known {
		return true
	}
	if _, known := j.scanners[obj]; known {
		return true
	}
	v := j.TypesInfo.Uses[id]
	if j.pathArgs[v] {
		if c, ok := j.parents[id].(*ast.CallExpr); !ok || j.functionName(c) != "os.Open" && j.functionName(c) != "os.ReadFile" {
			j.no(id, "an argument used as a path may contain arbitrary bytes")
		}
		return true
	}
	return false
}

func (e *writer) openFile(c *ast.CallExpr) string {
	result := "std::io::Result<std::fs::File>"
	body := `if path.is_empty() {
        Err(std::io::Error::from_raw_os_error(2))
    } else {
        options.open(path)
    }`
	if len(e.pathErrors) > 0 {
		e.messages = true
		result = "Result<std::fs::File, Vec<u8>>"
		body += `.map_err(|error| {
            let message = crate::system_errors::message(&error);
            [b"open ", path.as_encoded_bytes(), b": ", message.as_bytes()].concat()
        })`
	}
	e.helpers["open_file"] = `
pub(super) fn open_file(path: &std::ffi::OsStr) -> ` + result + ` {
    let mut options=std::fs::File::options();
    options.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        const BACKUP_SEMANTICS: u32 = 0x02000000;
        const SHARE_READ_WRITE: u32 = 3;
        options.custom_flags(BACKUP_SEMANTICS).share_mode(SHARE_READ_WRITE);
    }
    ` + body + `
}`
	path := c.Args[0]
	if e.pathArgs[e.object(path)] {
		return "open_file(" + e.ref(path) + ")"
	}
	if x, ok := path.(*ast.IndexExpr); ok && e.isArgList(x.X) {
		return "open_file(&" + e.expr(path) + ")"
	}
	return "open_file(std::ffi::OsStr::new(" + e.ref(path) + "))"
}

func (e *writer) newScanner(c *ast.CallExpr) string {
	e.helpers["lines"] = fileLines
	if e.usesText {
		e.helpers["lines"] += lineText
	}
	e.helpers["lines"] += "}"
	return "Lines::new(&" + e.expr(c.Args[0]) + ")"
}

func (e *writer) scannerCall(c *ast.CallExpr) string {
	sel := c.Fun.(*ast.SelectorExpr)
	return e.expr(sel.X) + "." + strings.ToLower(sel.Sel.Name) + "()"
}

const fileLines = `
pub(super) struct Lines<'a> {
    file: &'a std::fs::File,
    buffer: Vec<u8>,
    start: usize,
    end: usize,
    line: std::ops::Range<usize>,
    done: bool,
}

impl<'a> Lines<'a> {
    pub(super) fn new(file: &'a std::fs::File) -> Self {
        Self {file, buffer: vec![0; 4096], start: 0, end: 0, line: 0..0, done: false}
    }

    pub(super) fn scan(&mut self) -> bool {
        use std::io::Read;
        while !self.done {
            if let Some(n) = self.buffer[self.start..self.end].iter().position(|&b| b == b'\n') {
                self.line = self.start..self.start+n;
                self.start += n+1;
                return true;
            }
            let size=self.buffer.len();
            if self.start>0 && (self.end==size || self.start>size/2) {
                self.buffer.copy_within(self.start..self.end, 0);
                self.end-=self.start;
                self.start=0;
            }
            if self.end==size {
                if size==65536 {
                    self.done=true;
                    return false;
                }
                self.buffer.resize(size*2,0);
            }
            match self.file.read(&mut self.buffer[self.end..]) {
                Err(e) if e.kind()==std::io::ErrorKind::Interrupted => continue,
                Ok(0) | Err(_) => {
                    self.done=true;
                    self.line=self.start..self.end;
                    return self.start<self.end;
                }
                Ok(n)=> self.end+=n,
            }
        }
        false
    }

`
const lineText = `
    pub(super) fn text(&self) -> &[u8] {
        let line=&self.buffer[self.line.clone()];
        line.strip_suffix(b"\r").unwrap_or(line)
    }
`
