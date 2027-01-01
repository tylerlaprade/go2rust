package plain

import (
	"go/ast"
	"go/constant"
	"go/token"
	"go/types"
	"strings"
	"unicode/utf8"

	"golang.org/x/tools/go/packages"
)

type linePlan struct {
	lineReaders map[types.Object]bool
	lineReads   map[*ast.AssignStmt]bool
}

func (j *judge) lineReader(c *ast.CallExpr) {
	reader := j.newLocal(c)
	if reader == nil || !j.isStandardInput(c.Args[0]) {
		j.no(c, "a reader needs standard input and its own local variable")
		return
	}
	if j.scansTyped() {
		j.no(c, "standard input is read by both a reader and fmt.Scan")
		return
	}
	from := c.Args[0].(*ast.SelectorExpr)
	j.handles[from], j.handles[from.X], j.handles[from.Sel] = true, true, true
	j.lineReaders[reader] = true
}

func (j *judge) lineRead(c *ast.CallExpr) {
	method, ok := c.Fun.(*ast.SelectorExpr)
	if !ok || !j.lineReaders[j.object(method.X)] {
		return
	}
	end := j.TypesInfo.Types[c.Args[0]].Value
	if end == nil || end.ExactString() != "10" {
		j.no(c, "it reads up to something other than the end of a line")
		return
	}
	switch at := j.parents[c].(type) {
	case *ast.ExprStmt:
		j.fileMethod(c)
		return
	case *ast.AssignStmt:
		if len(at.Lhs) == 2 && isBlank(at.Lhs[1]) {
			j.fileMethod(c)
			j.lineReads[at] = true
			return
		}
	}
	j.no(c, "it asks whether a line was read")
}

func (j *judge) scansTyped() bool {
	found := false
	packages.Visit([]*packages.Package{j.Package}, func(p *packages.Package) bool {
		return p == j.Package || j.local[p.PkgPath] != ""
	}, func(p *packages.Package) {
		if p != j.Package && j.local[p.PkgPath] == "" {
			return
		}
		for _, obj := range p.TypesInfo.Uses {
			found = found || obj.Pkg() != nil && obj.Pkg().Path() == "fmt" && strings.HasPrefix(obj.Name(), "Scan")
		}
	})
	return found
}

func isBlank(x ast.Expr) bool {
	id, ok := x.(*ast.Ident)
	return ok && id.Name == "_"
}

func (j *judge) planTyped() {
	uses := map[types.Object][]ast.Expr{}
	for id, obj := range j.TypesInfo.Uses {
		uses[obj] = append(uses[obj], id)
	}
	typed := map[types.Object]bool{}
	var todo []ast.Expr
	take := func(place ast.Expr) {
		v, ok := j.object(place).(*types.Var)
		switch {
		case isBlank(place):
		case !ok || v.Parent() == j.Types.Scope() || v.Kind() != types.LocalVar || !types.Identical(v.Type(), types.Typ[types.String]):
			j.no(place, "a typed line is kept outside a local variable")
		case !typed[v]:
			typed[v] = true
			todo = append(todo, uses[v]...)
		}
	}
	for set := range j.lineReads {
		take(set.Lhs[0])
	}
	for len(todo) > 0 {
		x := todo[len(todo)-1]
		todo = todo[:len(todo)-1]
		switch p := j.parents[x].(type) {
		case *ast.ParenExpr:
			todo = append(todo, p)
			continue
		case *ast.BinaryExpr:
			other := p.X
			if other == x {
				other = p.Y
			}
			if (p.Op == token.EQL || p.Op == token.NEQ) && j.wholeText(other) {
				continue
			}
		case *ast.CallExpr:
			switch j.functionName(p) {
			case "strings.TrimSpace":
				todo = append(todo, p)
				continue
			case "strconv.Atoi":
				if j.parsed[p] {
					continue
				}
			case "strings.Contains", "strings.HasPrefix", "strings.HasSuffix":
				if p.Args[0] == x && j.wholeText(p.Args[1]) {
					continue
				}
			}
		case *ast.AssignStmt:
			written, read := -1, -1
			for i := range p.Lhs {
				if p.Lhs[i] == x {
					written = i
				}
				if i < len(p.Rhs) && p.Rhs[i] == x {
					read = i
				}
			}
			switch {
			case written >= 0 && (p.Tok == token.ASSIGN || p.Tok == token.DEFINE):
				continue
			case read >= 0 && (p.Tok == token.ASSIGN || p.Tok == token.DEFINE):
				take(p.Lhs[read])
				continue
			}
		}
		j.no(x, "a typed line may hold bytes outside UTF-8 here")
	}
}

func (j *judge) wholeText(x ast.Expr) bool {
	k := j.TypesInfo.Types[x].Value
	if k == nil || k.Kind() != constant.String {
		return false
	}
	text := constant.StringVal(k)
	return utf8.ValidString(text) && !strings.ContainsRune(text, utf8.RuneError)
}

func (e *writer) newLineReader(*ast.CallExpr) string {
	e.helpers["standard_input"] = standardInput
	e.helpers["LineReader"] = lineReader
	return "LineReader::default()"
}

func (e *writer) readLine(c *ast.CallExpr) string {
	return e.expr(c.Fun.(*ast.SelectorExpr).X) + ".read_line()"
}

func (e *writer) lineBinding(s *ast.AssignStmt) string {
	line := e.expr(s.Rhs[0])
	switch {
	case isBlank(s.Lhs[0]):
		return line + ";\n"
	case e.TypesInfo.Defs[s.Lhs[0].(*ast.Ident)] != nil:
		return "let mut " + e.name(e.object(s.Lhs[0])) + " = " + line + ";\n"
	}
	return e.expr(s.Lhs[0]) + " = " + line + ";\n"
}

const lineReader = `
#[derive(Default)]
pub(super) struct LineReader {
    unread: Vec<u8>,
}

impl LineReader {
    pub(super) fn read_line(&mut self) -> String {
        use std::io::Read;
        const CAPACITY: usize = 4096;
        let mut searched = 0;
        let end = loop {
            let newline = self.unread[searched..].iter().position(|&b| b == b'\n');
            if let Some(at) = newline {
                break searched + at + 1;
            }
            searched = self.unread.len();
            let mut buffer = [0; CAPACITY];
            let room = CAPACITY - searched % CAPACITY;
            match standard_input().read(&mut buffer[..room]) {
                Ok(read) if read > 0 => self.unread.extend_from_slice(&buffer[..read]),
                _ => break searched,
            }
        };
        let line: Vec<u8> = self.unread.drain(..end).collect();
        String::from_utf8_lossy(&line).into_owned()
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
