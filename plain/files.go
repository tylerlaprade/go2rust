package plain

import (
	"go/ast"
	"go/token"
	"go/types"
	"slices"

	"go2rust/rules"
)

type filePlan struct {
	removesFiles bool
	files        map[types.Object]bool
	created      map[types.Object]bool
	fileTests    map[*ast.IfStmt]fileTest
	testedNext   map[*ast.AssignStmt]bool
	scanners     map[types.Object]*ast.ForStmt
	handles      map[ast.Node]bool
	pathArgs     map[types.Object]bool

	byteText    map[types.Object]bool
	lineLists   map[types.Object]bool
	byteResults map[types.Object]bool

	scannerCalls map[types.Object]*ast.CallExpr
	keepsError   map[types.Object]bool
	scanTests    map[*ast.IfStmt]scanTest

	fileInfos map[types.Object]bool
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
	s, branch := j.checkedFirst(c)
	if s == nil {
		j.no(c, "the file and its error need a separate check")
		return
	}
	block := j.parents[s].(*ast.BlockStmt)
	after := slices.Index(block.List, ast.Stmt(branch.test)) + 1
	if j.functionBody(block) && after < len(block.List) {
		if closeFile, ok := block.List[after].(*ast.DeferStmt); ok && j.functionName(closeFile.Call) == "os.File.Close" {
			sel, ok := closeFile.Call.Fun.(*ast.SelectorExpr)
			if ok && j.object(sel.X) == branch.value {
				j.handles[closeFile] = true
				j.fileMethod(closeFile.Call)
				if j.functionName(c) == "os.Create" {
					j.created[branch.value] = true
				} else {
					j.files[branch.value] = false
				}
				j.reads[s] = branch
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
	case "io.ReadAll":
		j.checkReadAll(c)
	case "os.File.Read":
		j.inputRead(c)
	case "os.Open", "os.Create":
		j.openResult(c)
	case "math/rand.New":
		j.generator(c)
	case "math/rand.Seed":
		j.seeds(c)
	case "bufio.NewReader":
		j.lineReader(c)
	case "bufio.Reader.ReadString":
		j.lineRead(c)
	case "bufio.NewWriter":
		j.newWriter(c)
	case "os.Remove", "os.File.WriteString", "bufio.Writer.WriteString", "bufio.Writer.Flush":
		j.changesFile(c)
	case "os.Lstat", "os.Mkdir", "os.MkdirAll", "os.WriteFile":
		j.namedFile(c)
	case "os.Stat", "os.File.Stat":
		j.asksAboutFile(c)
	case "os.IsNotExist":
		if !j.handles[c] {
			j.no(c, "it asks whether an unchecked error means a file is missing")
		}
	case "io/fs.FileInfo.Size", "io/fs.FileInfo.IsDir":
		if sel, ok := c.Fun.(*ast.SelectorExpr); ok && j.fileInfos[j.object(sel.X)] {
			j.fileMethod(c)
		}
	case "bufio.NewScanner":
		if j.isStandardInput(c.Args[0]) {
			j.scansInput(c)
			return
		}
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

	case "bufio.Scanner.Scan", "bufio.Scanner.Text", "bufio.Scanner.Err":
		sel, ok := c.Fun.(*ast.SelectorExpr)
		if !ok || len(c.Args) != 0 {
			return
		}
		receiver := j.object(sel.X)
		loop, known := j.scanners[receiver]
		if !known {
			return
		}
		if j.functionName(c) == "bufio.Scanner.Err" {
			j.scanFailed(c, receiver)
			return
		}
		if j.functionName(c) == "bufio.Scanner.Scan" {
			next, ok := j.parents[c].(*ast.ForStmt)
			if loop != nil || !ok || next.Cond != c {
				j.no(c, "a scanner advances outside its reading loop")
				return
			}
			if !j.scansOnce(next, receiver) {
				j.no(c, "a scanner may be read again after its loop ends")
			}
			j.scanners[receiver] = next
		} else if loop == nil || c.Pos() <= loop.Body.Pos() || c.End() >= loop.Body.End() {
			j.no(c, "a line is read outside its scanning loop")
			return
		}
		j.fileMethod(c)
	}
}

func (j *judge) planFiles() {
	j.filePlan = filePlan{
		files:       map[types.Object]bool{},
		created:     map[types.Object]bool{},
		fileTests:   map[*ast.IfStmt]fileTest{},
		testedNext:  map[*ast.AssignStmt]bool{},
		scanners:    map[types.Object]*ast.ForStmt{},
		handles:     map[ast.Node]bool{},
		pathArgs:    map[types.Object]bool{},
		byteText:    map[types.Object]bool{},
		lineLists:   map[types.Object]bool{},
		byteResults: map[types.Object]bool{},

		scannerCalls: map[types.Object]*ast.CallExpr{},
		keepsError:   map[types.Object]bool{},
		scanTests:    map[*ast.IfStmt]scanTest{},

		fileInfos: map[types.Object]bool{},
	}
	j.generators = map[types.Object]bool{}
	j.linePlan = linePlan{lineReaders: map[types.Object]bool{}, lineReads: map[*ast.AssignStmt]bool{}}
	j.writerPlan = writerPlan{map[types.Object]types.Object{}, map[types.Object]token.Pos{}, map[types.Object]bool{}}
	for _, f := range j.Syntax {
		j.planReader(f)
	}
	j.planPaths()
	for _, f := range j.Syntax {
		for n := range ast.Preorder(f) {
			switch x := n.(type) {
			case *ast.IndexExpr:
				if j.isArgList(x.X) {
					if v := j.newLocal(x); v != nil {
						j.pathArgs[v] = true
						j.paths[x.X] = true
					} else if call, ok := j.parents[x].(*ast.CallExpr); ok && takesPath[j.functionName(call)] {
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
	j.planTyped()
}

func (j *judge) fileUse(id *ast.Ident) bool {
	obj := j.TypesInfo.Defs[id]
	if _, known := j.files[obj]; known {
		return true
	}
	if _, known := j.scanners[obj]; known || j.generators[obj] || j.lineReaders[obj] || j.created[obj] || j.writers[obj] != nil || j.fileInfos[obj] {
		return true
	}
	v := j.TypesInfo.Uses[id]
	if j.pathArgs[v] {
		if c, ok := j.parents[id].(*ast.CallExpr); !ok || !takesPath[j.functionName(c)] {
			j.no(id, "an argument used as a path may contain arbitrary bytes")
		}
		return true
	}
	return false
}

func (e *writer) openFile(c *ast.CallExpr) string {
	path := e.pathRef(c.Args[0])
	create := e.functionName(c) == "os.Create"
	if !e.removesFiles {
		method := "open"
		if create {
			method = "create"
		}
		return e.library("fs") + "::File::" + method + "(" + path + ")"
	}
	name, options := "open_file", "read(true)"
	if create {
		name, options = "create_file", "write(true).create(true).truncate(true)"
	}
	e.helpers[name] = `
pub(super) fn ` + name + `(path: impl AsRef<std::path::Path>) -> std::io::Result<std::fs::File> {
    let mut options = std::fs::File::options();
    #[cfg(windows)]
    std::os::windows::fs::OpenOptionsExt::share_mode(&mut options, 3);
    options.` + options + `.open(path)
}
`
	return name + "(" + path + ")"
}

func (e *writer) newScanner(c *ast.CallExpr) string {
	from := "std::io::stdin()"
	if !e.isStandardInput(c.Args[0]) {
		from = e.expr(c.Args[0]).prefix("&").code
	}
	if len(e.keepsError) == 0 {
		e.helpers["scan_lines"] = scanLines
	} else {
		e.helpers["scan_lines"] = failingLines
	}
	return "scan_lines(" + from + ")"
}

const failingLines = `
pub(super) fn scan_lines<R: std::io::Read>(file: R) -> ScanLines<R> {
    use std::io::{BufRead, BufReader};
    ScanLines { lines: BufReader::new(file).split(b'\n'), error: None }
}

pub(super) struct ScanLines<R> {
    lines: std::io::Split<std::io::BufReader<R>>,
    pub(super) error: Option<std::io::Error>,
}

impl<R: std::io::Read> Iterator for ScanLines<R> {
    type Item = Vec<u8>;

    fn next(&mut self) -> Option<Vec<u8>> {
        let mut line = self.lines.next()?.map_err(|err| self.error = Some(err)).ok()?;
        line.pop_if(|b| *b == b'\r');
        Some(line)
    }
}
`

func (j *judge) scannerOf(loop *ast.ForStmt) types.Object {
	c, ok := loop.Cond.(*ast.CallExpr)
	if !ok || !j.handles[c] || j.functionName(c) != "bufio.Scanner.Scan" {
		return nil
	}
	return j.object(c.Fun.(*ast.SelectorExpr).X)
}

func (e *writer) scannedLine(c *ast.CallExpr) string {
	return e.lines[e.object(c.Fun.(*ast.SelectorExpr).X)]
}

func (e *writer) lineLoop(loop *ast.ForStmt, scanner types.Object) (head, body string) {
	var reads []*ast.CallExpr
	for n := range ast.Preorder(loop.Body) {
		if c, ok := n.(*ast.CallExpr); ok && e.functionName(c) == "bufio.Scanner.Text" && e.object(c.Fun.(*ast.SelectorExpr).X) == scanner {
			reads = append(reads, c)
		}
	}
	from := e.name(scanner)
	if made := e.scannerCalls[scanner]; made != nil {
		from = e.newScanner(made)
	} else if e.keepsError[scanner] {
		from = "&mut " + from
	}
	list := loop.Body.List
	if len(reads) == 1 {
		if line := e.newLocal(reads[0]); line != nil && !e.hidesNames(e.parents[reads[0]], loop.Post, nil) && onlyDeclares(list, e.parents[reads[0]], line.Name()) {
			at := slices.Index(list, e.parents[reads[0]].(ast.Stmt))
			first := list[at]
			e.ownedBytes[line] = true
			if e.assigns(loop.Body, line) {
				head = "mut "
			}
			marks := rules.CommentMark(first.Pos()) + rules.TrailingMark(first.Pos(), first.End())
			return "for " + head + e.name(line) + " in " + from, e.statements(list[:at]) + marks + e.statements(list[at+1:]) + rules.CommentMark(loop.Body.Rbrace)
		}
		at := e.parents[reads[0]]
		if call, ok := at.(*ast.CallExpr); ok && e.builtin(call) == "append" {
			at = e.parents[call]
		}
		if set, ok := at.(*ast.AssignStmt); ok && slices.Contains(list, ast.Stmt(set)) {
			e.bytesOnlyRead[reads[0]] = true
		}
	}
	line := "_"
	if len(reads) > 0 {
		line = e.temp("line", "input", "text")
	}
	e.lines[scanner] = line
	return "for " + line + " in " + from, e.body(loop.Body)
}

func onlyDeclares(list []ast.Stmt, until ast.Node, name string) bool {
	for _, s := range list {
		if s == until {
			return true
		}
		declared, ok := s.(*ast.DeclStmt)
		if !ok || declared.Decl.(*ast.GenDecl).Tok != token.VAR {
			return false
		}
		for n := range ast.Preorder(declared) {
			if id, ok := n.(*ast.Ident); ok && id.Name == name {
				return false
			}
		}
		for _, spec := range declared.Decl.(*ast.GenDecl).Specs {
			if len(spec.(*ast.ValueSpec).Values) > 0 {
				return false
			}
		}
	}
	return false
}

func (e *writer) scansOnly(made *ast.AssignStmt, loop *ast.ForStmt) bool {
	scanner := e.scannerOf(loop)
	if scanner == nil || e.keepsError[scanner] || e.object(made.Lhs[0]) != scanner {
		return false
	}
	e.scannerCalls[scanner] = made.Rhs[0].(*ast.CallExpr)
	return true
}

func (j *judge) scansOnce(loop *ast.ForStmt, scanner types.Object) bool {
	var at ast.Node = loop
	if _, ok := j.parents[at].(*ast.LabeledStmt); ok {
		at = j.parents[at]
	}
	if init, ok := loop.Init.(*ast.AssignStmt); ok && j.object(init.Lhs[0]) == scanner {
		return true
	}
	block, ok := j.parents[at].(*ast.BlockStmt)
	return ok && slices.ContainsFunc(block.List, func(s ast.Stmt) bool {
		made, ok := s.(*ast.AssignStmt)
		return ok && made.Tok == token.DEFINE && j.object(made.Lhs[0]) == scanner
	})
}

const scanLines = `
pub(super) fn scan_lines(file: impl std::io::Read) -> impl Iterator<Item = Vec<u8>> {
    use std::io::{BufRead, BufReader};
    BufReader::new(file).split(b'\n').map_while(|line| {
        let mut line = line.ok()?;
        line.pop_if(|b| *b == b'\r');
        Some(line)
    })
}
`
