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

func (e *writer) planScans() {
	e.scanModes = map[string]scanMode{}
	e.scanned = map[types.Object]bool{}
	for _, file := range e.Syntax {
		for node := range ast.Preorder(file) {
			c, ok := node.(*ast.CallExpr)
			if !ok {
				continue
			}
			if name := e.scanName(c); name != "" {
				e.scanModes[name] = max(e.scanModes[name], e.scanUse(c))
				if len(c.Args) == 1 {
					e.scanned[e.object(c.Args[0].(*ast.UnaryExpr).X)] = true
				}
			}
		}
	}
}

func (e *writer) scanInput(c *ast.CallExpr) string {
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

func (e *writer) finishScans() {
	for name, mode := range e.scanModes {
		e.helpers["input"] = inputSource
		if name != "scan_newline" {
			e.helpers["first_input"] = firstInput
		}
		if name != "scan_uint" {
			e.helpers["line_end"] = lineEnd
		}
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
			if mode != scanFull {
				e.helpers[name] = "pub(super) fn scan_newline() -> std::io::Result<()> { with_input(line_end) }"
				continue
			}
			body = "line_end(input)"
		case "scan_uint":
			params = "value: &mut usize"
			fail, invalid := scanInvalid, scanInvalid
			if mode == scanFull {
				e.helpers["context"] = contextError
				e.parseCause("ErrRange")
				e.parseCause("ErrSyntax")
				fail = scanCause
				invalid = `Err(std::io::Error::other("expected integer"))`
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
			e.helpers[name] = fmt.Sprintf("pub(super) fn %s(%s) -> std::io::Result<()> { with_input(|input| { %s }) }", name, params, body)
		}
	}
}

const inputSource = `
struct Input {
    reader: Box<dyn std::io::Read + Send>,
    pending: std::collections::VecDeque<u8>,
}

impl Input {
    fn open() -> std::io::Result<Self> {
        let stdin = std::io::stdin();
        #[cfg(unix)]
        let reader = {
            use std::os::fd::AsFd;
            Box::new(std::fs::File::from(stdin.as_fd().try_clone_to_owned()?))
        };
        #[cfg(windows)]
        let reader: Box<dyn std::io::Read + Send> = {
            use std::io::IsTerminal;
            use std::os::windows::io::AsHandle;
            if stdin.is_terminal() {
                Box::new(stdin)
            } else {
                Box::new(std::fs::File::from(stdin.as_handle().try_clone_to_owned()?))
            }
        };
        Ok(Self {reader, pending: Default::default()})
    }

    fn next(&mut self) -> std::io::Result<Option<char>> {
        let mut bytes = [0; 4];
        for i in 0..bytes.len() {
            if let Some(b) = self.pending.pop_front() {
                bytes[i] = b;
            } else if let Err(error) = self.reader.read_exact(&mut bytes[i..=i]) {
                if error.kind() != std::io::ErrorKind::UnexpectedEof { return Err(error); }
                if i == 0 { return Ok(None); }
                self.pending.extend(&bytes[1..i]);
                return Ok(Some(char::REPLACEMENT_CHARACTER));
            }
            match std::str::from_utf8(&bytes[..=i]) {
                Ok(text) => return Ok(text.chars().next()),
                Err(e) if e.error_len().is_none() => continue,
                Err(_) => {
                    self.pending.extend(&bytes[1..=i]);
                    return Ok(Some(char::REPLACEMENT_CHARACTER));
                }
            }
        }
        unreachable!()
    }
}

fn with_input(read: impl FnOnce(&mut Input) -> std::io::Result<()>) -> std::io::Result<()> {
    use std::sync::Mutex;
    static READER: Mutex<Option<Input>> = Mutex::new(None);
    let mut reader = READER.lock().unwrap();
    if reader.is_none() {
        *reader = Some(Input::open()?);
    }
    let input = reader.as_mut().unwrap();
    input.pending.clear();
    read(input)
}
`

const readInput = `
fn read_input(read: impl FnOnce(&mut Input, &mut isize) -> std::io::Result<()>) -> (isize, Option<Failure>) {
    let mut count = 0;
    let result = with_input(|input| read(input, &mut count));
    (count, result.err().map(|err| std::sync::Arc::new(err) as Failure))
}
`

const firstInput = `
fn first_input(input: &mut Input, line: bool) -> std::io::Result<char> {
    while let Some(c) = input.next()? {
        if line && c == '\n' { return Err(std::io::Error::other("unexpected newline")); }
        if !c.is_whitespace() { return Ok(c); }
    }
    Err(std::io::Error::other("EOF"))
}
`

const lineEnd = `
fn line_end(input: &mut Input) -> std::io::Result<()> {
    while let Some(c) = input.next()? {
        if c == '\n' { break; }
        if !c.is_whitespace() { return Err(std::io::Error::other("expected newline")); }
    }
    Ok(())
}
`

const scanLine = `
        let mut word = String::from(first_input(input, true)?);
        let mut next = input.next()?;
        while let Some(c) = next.filter(|c| !c.is_whitespace()) {
            word.push(c);
            next = input.next()?;
        }
        *value = word;
        %s
        if matches!(next, None | Some('\n')) { Ok(()) } else { line_end(input) }
`

const scanUint = `
        let first = first_input(input, false)?;
        if !first.is_ascii_digit() && first != '_' {
            return %s;
        }
        let mut text = String::from(first);
        let mut next = input.next()?;
        let base = match (first, next) {
            ('0', Some('x'|'X')) => 16,
            ('0', Some('o'|'O')) => 8,
            ('0', Some('b'|'B')) => 2,
            ('0', _) => 8,
            _ => 10,
        };
        if first == '0' && let Some(prefix @ ('x'|'X'|'o'|'O'|'b'|'B')) = next {
            text.push(prefix);
            next = input.next()?;
        }
        let start = if text.len() == 2 { 2 } else { 0 };
        while let Some(c) = next.filter(|c| *c == '_' || c.is_digit(base)) {
            text.push(c);
            next = input.next()?;
        }
        let digits = &text[start..];
        let result = usize::from_str_radix(&digits.replace('_', ""), base);
        if let Ok(n) = result && !text.starts_with('_') && !text.ends_with('_') && !text.contains("__") {
            *value = n;
            %s
            return Ok(());
        }
        %s
`

const scanInvalid = `Err(std::io::ErrorKind::InvalidInput.into())`

const scanCause = `
        let cause = match result {
            Err(e) if e.kind() == &std::num::IntErrorKind::PosOverflow => out_of_range(),
            _ => invalid_syntax(),
        };
        let message = format!("strconv.ParseUint: parsing {text:?}: {cause}");
        Err(std::io::Error::other(Context {message, cause: Some(cause)}))
`
