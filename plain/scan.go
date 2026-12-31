package plain

import (
	"fmt"
	"go/ast"
	"go/token"
	"go/types"
)

func (j *judge) scanAddress(x *ast.UnaryExpr) bool {
	c, ok := j.parents[x].(*ast.CallExpr)
	if !ok || len(c.Args) != 1 || x.Op != token.AND {
		return false
	}
	v, ok := j.object(x.X).(*types.Var)
	if !ok || v.Parent() == j.Types.Scope() {
		return false
	}
	switch j.functionName(c) {
	case "fmt.Scan":
		return types.Identical(v.Type(), types.Typ[types.Uint])
	case "fmt.Scanln":
		return types.Identical(v.Type(), types.Typ[types.String])
	}
	return false
}

func (j *judge) checkScan(c *ast.CallExpr) {
	if len(c.Args) == 0 && j.functionName(c) == "fmt.Scanln" {
		return
	}
	if len(c.Args) == 1 {
		if x, ok := c.Args[0].(*ast.UnaryExpr); ok && j.scanAddress(x) {
			return
		}
	}
	j.no(c, "this scan needs another input type or more than one destination")
}

type scanMode uint8

const (
	scanIgnored scanMode = iota
	scanChecked
	scanPrinted
	scanFull
)

func (e *writer) scanUse(c *ast.CallExpr) scanMode {
	switch set := e.parents[c].(type) {
	case *ast.ExprStmt:
		return scanIgnored
	case *ast.AssignStmt:
		if set.Tok != token.DEFINE || len(set.Lhs) != 2 || set.Lhs[0].(*ast.Ident).Name != "_" {
			return scanFull
		}
		err := e.object(set.Lhs[1])
		block, ok := e.parents[set].(*ast.BlockStmt)
		if !ok || err == nil || !failure(err.Type()) {
			return scanFull
		}
		mode := scanChecked
		for n := range ast.Preorder(block) {
			id, ok := n.(*ast.Ident)
			if !ok || e.TypesInfo.Uses[id] != err {
				continue
			}
			switch use := e.parents[id].(type) {
			case *ast.BinaryExpr:
				if !e.TypesInfo.Types[use.X].IsNil() && !e.TypesInfo.Types[use.Y].IsNil() {
					return scanFull
				}
			case *ast.CallExpr:
				if e.functionName(c) != "fmt.Scanln" || e.functionName(use) != "fmt.Println" {
					return scanFull
				}
				statement := e.parents[use]
				body := e.parents[statement]
				branch, ok := e.parents[body].(*ast.IfStmt)
				if !ok || e.messageGuard(branch) != err || body != branch.Body {
					return scanFull
				}
				mode = scanPrinted
			default:
				return scanFull
			}
		}
		return mode
	}
	return scanFull
}

func (e *writer) scanBinding(s *ast.AssignStmt) string {
	if len(s.Rhs) != 1 {
		return ""
	}
	c, ok := s.Rhs[0].(*ast.CallExpr)
	if !ok || e.scanName(c) == "" || e.scanModes[e.scanName(c)] == scanFull {
		return ""
	}
	return "let " + e.name(e.object(s.Lhs[1])) + " = " + e.scanInput(c) + ".err();\n"
}

func (j *judge) scanName(c *ast.CallExpr) string {
	switch j.functionName(c) {
	case "fmt.Scan":
		return "scan_uint"
	case "fmt.Scanln":
		if len(c.Args) == 0 {
			return "scan_newline"
		}
		return "scan_line"
	}
	return ""
}

func (e *writer) waitsForEnter(c *ast.CallExpr) bool {
	return e.scanName(c) == "scan_newline" && e.scanUse(c) == scanIgnored
}

func (e *writer) planScans() {
	e.scanModes = map[string]scanMode{}
	e.scanned = map[types.Object]bool{}
	for _, file := range e.Syntax {
		for node := range ast.Preorder(file) {
			c, ok := node.(*ast.CallExpr)
			if !ok {
				continue
			}
			if name := e.scanName(c); name != "" && !e.waitsForEnter(c) {
				e.scanModes[name] = max(e.scanModes[name], e.scanUse(c))
				if len(c.Args) == 1 {
					e.scanned[e.object(c.Args[0].(*ast.UnaryExpr).X)] = true
				}
			}
		}
	}
}

func (e *writer) scanInput(c *ast.CallExpr) string {
	if e.waitsForEnter(c) {
		e.goInput = true
		return "let _ = go_input::scan_line_like_go(&mut [])"
	}
	name := e.scanName(c)
	var arg string
	if len(c.Args) > 0 {
		addr := c.Args[0].(*ast.UnaryExpr)
		arg = "&mut " + e.name(e.object(addr.X))
	}
	call := name + "(" + arg + ")"
	if _, ignored := e.parents[c].(*ast.ExprStmt); ignored && e.scanModes[name] != scanFull {
		return "let _ = " + call
	}
	return call
}

func (e *writer) hasScan(name string) bool { _, ok := e.scanModes[name]; return ok }

func (e *writer) finishScans() {
	if len(e.scanModes) == 0 {
		return
	}
	var methods string
	if e.hasScan("scan_line") || e.hasScan("scan_uint") {
		methods += scanWord
	}
	if e.hasScan("scan_line") || e.hasScan("scan_newline") {
		methods += lineEnd
	}
	e.helpers["input"] = inputSource + methods + "}\n"
	for name, mode := range e.scanModes {
		count, params, body := "", "", ""
		if mode == scanFull {
			e.failureType()
			count = "*count = 1;"
			e.helpers["read_input"] = readInput
		}
		switch name {
		case "scan_line":
			params = "value: &mut String"
			body = fmt.Sprintf(scanLine, count)
		case "scan_newline":
			body = "input.line_end()"
		case "scan_uint":
			params = "value: &mut usize"
			fail, invalid := scanInvalid, scanInvalid
			if mode == scanFull {
				e.helpers["context"] = contextError
				e.parseCause("ErrRange")
				e.parseCause("ErrSyntax")
				fail = scanCause
				invalid = `Err(io::Error::other("expected integer"))`
			}
			body = fmt.Sprintf(scanUint, invalid, count, fail)
		default:
			panic(name)
		}
		if mode == scanFull {
			param := "count"
			if name == "scan_newline" {
				param = "_"
			}
			e.helpers[name] = fmt.Sprintf("pub(super) fn %s(%s) -> (isize, Option<Failure>) { read_input(|input, %s| { %s }) }", name, params, param, body)
		} else {
			e.helpers[name] = fmt.Sprintf("pub(super) fn %s(%s) -> io::Result<()> { let mut input = Input::open()?; %s }", name, params, body)
		}
	}
}

const inputSource = `
use std::io::{self, Read};

struct Input {
    reader: Box<dyn Read>,
    bytes: Vec<u8>,
}

impl Input {
    fn open() -> io::Result<Self> {
        let stdin = io::stdin();
        #[cfg(unix)]
        let reader = {
            use std::os::fd::AsFd;
            Box::new(std::fs::File::from(stdin.as_fd().try_clone_to_owned()?))
        };
        #[cfg(windows)]
        let reader: Box<dyn Read> = {
            use std::io::IsTerminal;
            use std::os::windows::io::AsHandle;
            if stdin.is_terminal() {
                Box::new(stdin)
            } else {
                Box::new(std::fs::File::from(stdin.as_handle().try_clone_to_owned()?))
            }
        };
        Ok(Self {reader, bytes: Vec::new()})
    }

    fn next(&mut self) -> io::Result<Option<char>> {
        loop {
            match str::from_utf8(&self.bytes) {
                Ok(text) if !text.is_empty() => {
                    let c = text.chars().next();
                    self.bytes.clear();
                    return Ok(c);
                }
                Err(e) if e.error_len().is_some() => break,
                _ => {}
            }
            let mut byte = [0];
            match self.reader.read_exact(&mut byte) {
                Ok(()) => self.bytes.push(byte[0]),
                Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => break,
                Err(e) => return Err(e),
            }
        }
        if self.bytes.is_empty() { return Ok(None); }
        self.bytes.remove(0);
        Ok(Some(char::REPLACEMENT_CHARACTER))
    }
`

const readInput = `
fn read_input(read: impl FnOnce(&mut Input, &mut isize) -> io::Result<()>) -> (isize, Option<Failure>) {
    let mut count = 0;
    let result = Input::open().and_then(|mut input| read(&mut input, &mut count));
    (count, result.err().map(|err| std::sync::Arc::new(err) as Failure))
}
`

const scanWord = `
    fn word(&mut self, line: bool, mut accept: impl FnMut(&str, char) -> bool) -> io::Result<(String, Option<char>)> {
        let mut text = String::new();
        while let Some(c) = self.next()? {
            if text.is_empty() && c.is_whitespace() {
                if line && c == '\n' { return Err(io::Error::other("unexpected newline")); }
                continue;
            }
            if !accept(&text, c) { return Ok((text, Some(c))); }
            text.push(c);
        }
        if text.is_empty() { return Err(io::Error::other("EOF")); }
        Ok((text, None))
    }
`

const lineEnd = `
    fn line_end(&mut self) -> io::Result<()> {
        while let Some(c) = self.next()? {
            if c == '\n' { break; }
            if !c.is_whitespace() { return Err(io::Error::other("expected newline")); }
        }
        Ok(())
    }
`

const scanLine = `
        let (word, discarded) = input.word(true, |_, c| !c.is_whitespace())?;
        *value = word;
        %sif matches!(discarded, None | Some('\n')) { Ok(()) } else { input.line_end() }
`

const scanUint = `
        let (mut base, mut prefix) = (10, 0);
        let (text, _discarded) = input.word(false, |word, c| {
            if word == "0" {
                (base, prefix) = match c {
                    'x' | 'X' => (16, 2),
                    'o' | 'O' => (8, 2),
                    'b' | 'B' => (2, 2),
                    _ => (8, 0),
                };
                if prefix != 0 { return true; }
            }
            c == '_' || c.is_digit(base)
        })?;
        if text.is_empty() { return %s; }
        let result = usize::from_str_radix(&text[prefix..].replace('_', ""), base);
        if let Ok(n) = result && !text.starts_with('_') && !text.ends_with('_') && !text.contains("__") {
            *value = n;
            %sreturn Ok(());
        }
        %s
`

const scanInvalid = `Err(io::ErrorKind::InvalidInput.into())`

const scanCause = `
        let cause = match result {
            Err(e) if e.kind() == &std::num::IntErrorKind::PosOverflow => out_of_range(),
            _ => invalid_syntax(),
        };
        let message = format!("strconv.ParseUint: parsing {text:?}: {cause}");
        Err(io::Error::other(Context {message, cause: Some(cause)}))
`
