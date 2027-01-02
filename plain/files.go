package plain

import (
	"go/ast"
	"go/token"
	"go/types"
	"maps"
	"slices"

	"go2rust/rules"
)

type filePlan struct {
	files      map[types.Object]bool
	created    map[types.Object]bool
	fileTests  map[*ast.IfStmt]fileTest
	testedNext map[*ast.AssignStmt]bool
	scanners   map[types.Object]*ast.ForStmt
	handles    map[ast.Node]bool
	pathArgs   map[types.Object]bool

	pathErrors  map[types.Object]bool
	byteText    map[types.Object]bool
	lineLists   map[types.Object]bool
	byteResults map[types.Object]bool

	filePaths    map[types.Object]ast.Expr
	scannedPaths map[types.Object]ast.Expr
	scannedLater []types.Object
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
	path := c.Args[0]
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
				j.filePaths[branch.value] = path
				j.reads[s] = branch
				if branch.used {
					j.namesPath(branch.err, path)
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
			j.no(c, "it asks about an error that isn't from looking up a fixed name in the program's own folder")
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
		j.scannedPaths[scanner] = j.filePaths[handle]
		if !j.openedJustBefore(c, handle) {
			j.scannedLater = append(j.scannedLater, handle)
		}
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
		pathErrors:  map[types.Object]bool{},
		byteText:    map[types.Object]bool{},
		lineLists:   map[types.Object]bool{},
		byteResults: map[types.Object]bool{},

		filePaths:    map[types.Object]ast.Expr{},
		scannedPaths: map[types.Object]ast.Expr{},
		scannerCalls: map[types.Object]*ast.CallExpr{},
		keepsError:   map[types.Object]bool{},
		scanTests:    map[*ast.IfStmt]scanTest{},

		fileInfos: map[types.Object]bool{},
	}
	j.generators = map[types.Object]bool{}
	j.linePlan = linePlan{lineReaders: map[types.Object]bool{}, lineReads: map[*ast.AssignStmt]bool{}}
	j.writerPlan = writerPlan{map[types.Object]types.Object{}, map[types.Object]token.Pos{}, map[types.Object]bool{}, map[types.Object]string{}}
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
	j.keepScannedPaths()
	j.settlePathErrors()
	j.passedAsText()
	j.settleWriters()
	if len(j.scanners) > 0 {
		j.planBytes()
	}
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

func (j *judge) bytePaths() bool {
	return slices.Contains(slices.Collect(maps.Values(j.pathErrors)), true)
}

func (j *judge) settlePathErrors() {
	bytes := j.bytePaths()
	for err := range j.pathErrors {
		j.pathErrors[err] = bytes
	}
}

func (e *writer) openFile(c *ast.CallExpr) string {
	result := "std::io::Result<std::fs::File>"
	name, options := "open_file", `options.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        const BACKUP_SEMANTICS: u32 = 0x02000000;
        options.custom_flags(BACKUP_SEMANTICS).share_mode(3);
    }`
	create := e.functionName(c) == "os.Create"
	if create {
		name, options = "create_file", `options.read(true).write(true).create(true).truncate(true);
    #[cfg(windows)]
    std::os::windows::fs::OpenOptionsExt::share_mode(&mut options, 3);`
	}
	open := "options.open(path)"
	if len(e.pathErrors) > 0 {
		e.helpers["message"] = errorMessage
		reason := "message(&error)"
		if create {
			reason = "reason"
		}
		text, failed := "String", `format!("open {}: {}", path.display(), `+reason+`)`
		if e.bytePaths() {
			text, failed = "Vec<u8>", `[b"open ", path.as_os_str().as_encoded_bytes(), b": ", `+reason+`.as_bytes()].concat()`
		}
		if create {
			failed = `{
        let ends_in_backslash = path.as_os_str().as_encoded_bytes().ends_with(br"\");
        let reason = if cfg!(windows) && path.is_dir() && !ends_in_backslash {
            "is a directory".to_string()
        } else {
            message(&error)
        };
        ` + failed + `
    }`
		}
		result = "Result<std::fs::File, " + text + ">"
		open = `let opened = if path.as_os_str().is_empty() {
        Err(std::io::Error::from_raw_os_error(2))
    } else {
        options.open(path)
    };
    opened.map_err(|error| ` + failed + `)`
	}
	e.helpers[name] = `
pub(super) fn ` + name + `(path: impl AsRef<std::path::Path>) -> ` + result + ` {
    let path = path.as_ref();
    let mut options = std::fs::File::options();
    ` + options + `
    ` + open + `
}`
	return name + "(" + e.openedPath(c) + ")"
}

func (e *writer) newScanner(c *ast.CallExpr) string {
	from, text := "standard_input()", `"/dev/stdin"`
	if e.isStandardInput(c.Args[0]) {
		e.helpers["standard_input"] = standardInput
	} else {
		from = e.expr(c.Args[0]).prefix("&").code
		text = e.namedPath(e.object(c.Args[0]))
		if path := e.scannedPaths[e.newLocal(c)]; e.isArgIndex(path) {
			text = e.expr(path).code
		}
	}
	if len(e.keepsError) == 0 {
		e.helpers["scan_lines"] = scanLines
		return "scan_lines(" + from + ")"
	}
	e.helpers["message"] = errorMessage
	e.helpers["scan_lines"] = failingLines(e.bytePaths())
	return "scan_lines(" + from + ", " + text + ")"
}

func failingLines(bytes bool) string {
	path, name, own, text := "&str", "String", "path.to_string()", "String"
	failed := `format!("read {}: {}", self.path, message(&error))`
	long := `"bufio.Scanner: token too long".to_string()`
	if bytes {
		path, name, own, text = "impl AsRef<std::ffi::OsStr>", "std::ffi::OsString", "path.as_ref().to_owned()", "Vec<u8>"
		failed = `[b"read ", self.path.as_encoded_bytes(), b": ", message(&error).as_bytes()].concat()`
		long = `b"bufio.Scanner: token too long".to_vec()`
	}
	return `
pub(super) fn scan_lines<R: std::io::Read>(file: R, path: ` + path + `) -> ScanLines<R> {
    ScanLines {
        reader: std::io::BufReader::with_capacity(4096, file),
        path: ` + own + `,
        ended: false,
        error: None,
    }
}

pub(super) struct ScanLines<R> {
    reader: std::io::BufReader<R>,
    path: ` + name + `,
    ended: bool,
    pub(super) error: Option<` + text + `>,
}

impl<R: std::io::Read> Iterator for ScanLines<R> {
    type Item = Vec<u8>;

    fn next(&mut self) -> Option<Vec<u8>> {
        use std::io::{BufRead, Read};
        if self.ended {
            return None;
        }
        let mut line = Vec::new();
        let read = self.reader.by_ref().take(65536).read_until(b'\n', &mut line);
        self.error = read.err().map(|error| ` + failed + `);
        self.ended = line.pop_if(|b| *b == b'\n').is_none();
        if line.len() == 65536 {
            self.error = Some(` + long + `);
            return None;
        }
        if self.ended && line.is_empty() {
            return None;
        }
        line.pop_if(|b| *b == b'\r');
        Some(line)
    }
}
`
}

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
    use std::io::{BufRead, Read};
    let mut reader = std::io::BufReader::with_capacity(4096, file);
    let mut ended = false;
    std::iter::from_fn(move || {
        if ended {
            return None;
        }
        let mut line = Vec::new();
        let _ = reader.by_ref().take(65536).read_until(b'\n', &mut line);
        ended = line.pop_if(|b| *b == b'\n').is_none();
        if ended && (line.is_empty() || line.len() == 65536) {
            return None;
        }
        line.pop_if(|b| *b == b'\r');
        Some(line)
    })
}
`
