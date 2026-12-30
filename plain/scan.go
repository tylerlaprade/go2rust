package plain

import (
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

func (e *writer) scanInput(c *ast.CallExpr) string {
	e.failureType()
	e.helpers["input"] = inputSource
	if len(c.Args) == 0 {
		e.helpers["scan_newline"] = scanNewline
		e.helpers["line_end"] = lineEnd
		return "scan_newline()"
	}
	addr := c.Args[0].(*ast.UnaryExpr)
	arg := "(&mut " + e.name(e.object(addr.X)) + ")"
	e.helpers["first_input"] = firstInput
	if e.functionName(c) == "fmt.Scan" {
		e.helpers["context"] = contextError
		e.parseCause("ErrRange")
		e.parseCause("ErrSyntax")
		e.helpers["scan_uint"] = scanUint
		return "scan_uint" + arg
	}
	e.helpers["line_end"] = lineEnd
	e.helpers["scan_line"] = scanLine
	return "scan_line" + arg
}

const inputSource = `
struct Input {
    reader: Box<dyn std::io::Read>,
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
        let reader: Box<dyn std::io::Read> = {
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

fn read_input(read: impl FnOnce(&mut Input, &mut isize) -> std::io::Result<()>) -> (isize, Option<Failure>) {
    let mut count = 0;
    let result = Input::open().and_then(|mut input| read(&mut input, &mut count));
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

const scanNewline = `
fn scan_newline() -> (isize, Option<Failure>) {
    read_input(|input, _| line_end(input))
}
`

const scanLine = `
fn scan_line(value: &mut String) -> (isize, Option<Failure>) {
    read_input(|input, count| {
        let mut word = String::from(first_input(input, true)?);
        let mut next = input.next()?;
        while let Some(c) = next.filter(|c| !c.is_whitespace()) {
            word.push(c);
            next = input.next()?;
        }
        *value = word;
        *count = 1;
        if matches!(next, None | Some('\n')) { Ok(()) } else { line_end(input) }
    })
}
`

const scanUint = `
fn scan_uint(value: &mut usize) -> (isize, Option<Failure>) {
    read_input(|input, count| {
        let first = first_input(input, false)?;
        if !first.is_ascii_digit() && first != '_' {
            return Err(std::io::Error::other("expected integer"));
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
        let cause = match result {
            Err(e) if e.kind() == &std::num::IntErrorKind::PosOverflow => out_of_range(),
            Ok(n) if !text.starts_with('_') && !text.ends_with('_') && !text.contains("__") => {
                *value = n;
                *count = 1;
                return Ok(());
            }
            _ => invalid_syntax(),
        };
        let message = format!("strconv.ParseUint: parsing {text:?}: {cause}");
        Err(std::io::Error::other(Context {message, cause: Some(cause)}))
    })
}
`
