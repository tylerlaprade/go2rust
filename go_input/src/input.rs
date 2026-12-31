#[cfg_attr(unix, path = "stdin_unix.rs")]
#[cfg_attr(windows, path = "stdin_windows.rs")]
mod stdin;

use std::io;
use std::str;

pub const EOF: &str = "EOF";

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Newline {
    Space,
    End,
}

pub struct Input {
    newline: Newline,
    stdin: Option<stdin::Stdin>,
    undecoded: Vec<u8>,
    put_back: Option<char>,
    ended: bool,
}

impl Input {
    pub fn new(newline: Newline) -> Self {
        Self {
            newline,
            stdin: None,
            undecoded: Vec::new(),
            put_back: None,
            ended: false,
        }
    }

    pub fn next(&mut self) -> Result<Option<char>, String> {
        if self.ended {
            return Ok(None);
        }
        let next = match self.put_back.take() {
            Some(c) => Some(c),
            None => self.decode().map_err(|e| read_error(&e))?,
        };
        self.ended = match next {
            Some(c) => c == '\n' && self.newline == Newline::End,
            None => true,
        };
        Ok(next)
    }

    pub fn put_back(&mut self, c: char) {
        self.put_back = Some(c);
        self.ended = false;
    }

    pub fn accept(&mut self, allowed: &str, text: &mut String) -> Result<bool, String> {
        match self.next()? {
            Some(c) if allowed.contains(c) => {
                text.push(c);
                Ok(true)
            }
            Some(c) => {
                self.put_back(c);
                Ok(false)
            }
            None => Ok(false),
        }
    }

    pub fn accept_all(&mut self, allowed: &str, text: &mut String) -> Result<(), String> {
        while self.accept(allowed, text)? {}
        Ok(())
    }

    pub fn skip_space(&mut self) -> Result<(), String> {
        while let Some(c) = self.next()? {
            if c == '\n' && self.newline == Newline::End {
                return Err("unexpected newline".to_string());
            }
            if !c.is_whitespace() {
                self.put_back(c);
                return Ok(());
            }
        }
        Err(EOF.to_string())
    }

    pub fn expect_more(&mut self) -> Result<(), String> {
        let c = self.next()?.ok_or(EOF)?;
        self.put_back(c);
        Ok(())
    }

    pub fn finish_line(&mut self) -> Result<(), String> {
        while let Some(c) = self.next()? {
            if c == '\n' {
                break;
            }
            if !c.is_whitespace() {
                return Err("expected newline".to_string());
            }
        }
        Ok(())
    }

    fn decode(&mut self) -> io::Result<Option<char>> {
        loop {
            match str::from_utf8(&self.undecoded) {
                Ok(text) => {
                    if let Some(c) = text.chars().next() {
                        self.undecoded.clear();
                        return Ok(Some(c));
                    }
                }
                Err(e) if e.error_len().is_some() => break,
                Err(_) => {}
            }
            match self.read_byte()? {
                Some(byte) => self.undecoded.push(byte),
                None if self.undecoded.is_empty() => return Ok(None),
                None => break,
            }
        }
        self.undecoded.remove(0);
        Ok(Some(char::REPLACEMENT_CHARACTER))
    }

    fn read_byte(&mut self) -> io::Result<Option<u8>> {
        if let Some(stdin) = &mut self.stdin {
            return stdin.read_byte();
        }
        self.stdin.insert(stdin::Stdin::open()?).read_byte()
    }
}

fn read_error(error: &io::Error) -> String {
    let text = error.to_string();
    let text = text.split(" (os error").next().unwrap_or_default();
    format!("read /dev/stdin: {}", stdin::in_go_case(text))
}
