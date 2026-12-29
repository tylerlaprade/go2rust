use std::cmp::Ordering;
use std::sync::atomic::AtomicU32;
use std::sync::OnceLock;

use crate::go::Variadic;
use crate::iface::{Iface, Kind, Type};
use crate::mem::read_any;
use crate::slice::Slice;
use crate::string::GoString;

#[derive(Clone, Copy)]
struct How {
    verb: u8,
    minus: bool,
    plus: bool,
    space: bool,
    zero: bool,
    sharp: bool,
    names: bool,
    width: usize,
    precision: Option<usize>,
}

const PLAIN: How = How { verb: b'v', minus: false, plus: false, space: false, zero: false, sharp: false, names: false, width: 0, precision: None };

#[derive(Clone, Copy)]
struct Value {
    t: &'static Type,
    at: *const u8,
}

impl Value {
    fn read<T: Copy>(self) -> T {
        unsafe { read_any(self.at as *const T) }
    }

    fn elem(self) -> &'static Type {
        (self.t.elem.expect("go2rust: a type of elements names their type"))()
    }

    fn integer(self) -> Option<(bool, u64)> {
        let signed = |v: i64| (v < 0, v.unsigned_abs());
        Some(match self.t.kind {
            Kind::Int | Kind::Int64 => signed(self.read()),
            Kind::Int8 => signed(self.read::<i8>().into()),
            Kind::Int16 => signed(self.read::<i16>().into()),
            Kind::Int32 => signed(self.read::<i32>().into()),
            Kind::Uint | Kind::Uint64 | Kind::Uintptr => (false, self.read()),
            Kind::Uint8 => (false, self.read::<u8>().into()),
            Kind::Uint16 => (false, self.read::<u16>().into()),
            Kind::Uint32 => (false, self.read::<u32>().into()),
            _ => return None,
        })
    }

    fn fields(self) -> impl Iterator<Item = Value> {
        self.t.fields.iter().map(move |f| Value { t: (f.typ)(), at: self.at.wrapping_add(f.offset) })
    }

    fn items(self) -> impl ExactSizeIterator<Item = Value> {
        let (first, len) = match self.t.kind {
            Kind::Array => (self.at, self.t.len),
            Kind::Slice => {
                let s = self.read::<Slice<u8>>();
                (s.data().raw() as *const u8, s.len() as usize)
            }
            _ => unsettled(self.t.name),
        };
        let t = self.elem();
        (0..len).map(move |i| Value { t, at: first.wrapping_add(i * t.rsize) })
    }

    fn entries(self) -> Vec<(Value, Value)> {
        let (key, elem) = ((self.t.key.expect("go2rust: a map type names its key's type"))(), self.elem());
        let mut entries: Vec<(Value, Value)> = unsafe { crate::map::entries(self.t, self.read()) }.into_iter().map(|(k, v)| (Value { t: key, at: k }, Value { t: elem, at: v })).collect();
        entries.sort_by(|a, b| a.0.order(b.0));
        entries
    }

    fn order(self, other: Value) -> Ordering {
        if let (Some((below, a)), Some((other_below, b))) = (self.integer(), other.integer()) {
            return other_below.cmp(&below).then(if below { b.cmp(&a) } else { a.cmp(&b) });
        }
        let floats = |a: f64, b: f64| a.partial_cmp(&b).unwrap_or_else(|| b.is_nan().cmp(&a.is_nan()));
        let parts = |mut pairs: std::iter::Zip<std::vec::IntoIter<Value>, std::vec::IntoIter<Value>>| pairs.find_map(|(a, b)| Some(a.order(b)).filter(|o| o.is_ne())).unwrap_or(Ordering::Equal);
        match self.t.kind {
            Kind::Bool => self.read::<bool>().cmp(&other.read()),
            Kind::Float32 => floats(self.read::<f32>().into(), other.read::<f32>().into()),
            Kind::Float64 => floats(self.read(), other.read()),
            Kind::String => self.read::<GoString>().as_bytes().cmp(other.read::<GoString>().as_bytes()),
            Kind::Struct => parts(self.fields().collect::<Vec<_>>().into_iter().zip(other.fields().collect::<Vec<_>>())),
            Kind::Array => parts(self.items().collect::<Vec<_>>().into_iter().zip(other.items().collect::<Vec<_>>())),
            _ => unsettled(self.t.name),
        }
    }

    fn prints_itself(self) -> bool {
        self.t.methods.iter().any(|m| matches!(m.name.split('(').next(), Some("Error" | "String" | "GoString" | "Format")))
    }

    fn show(self, out: &mut Vec<u8>, how: How) {
        if self.prints_itself() {
            unsettled(self.t.name)
        }
        if let Some((negative, v)) = self.integer() {
            return how.integer(out, negative, v);
        }
        match self.t.kind {
            Kind::Bool if !matches!(how.verb, b'v' | b't') => how.unsettled("a bool"),
            Kind::Bool => how.pad(out, if self.read() { b"true" } else { b"false" }),
            Kind::Float32 => how.float(out, self.read::<f32>().into(), true),
            Kind::Float64 => how.float(out, self.read(), false),
            Kind::String => how.text(out, self.read::<GoString>().as_bytes()),
            Kind::Slice | Kind::Array if self.elem().kind == Kind::Uint8 && matches!(how.verb, b's' | b'x' | b'X') => {
                how.text(out, &self.items().map(|b| b.read()).collect::<Vec<u8>>())
            }
            Kind::Slice | Kind::Array => listed(out, b"[", self.items(), b"]", |out, item| item.show(out, how)),
            Kind::Struct => listed(out, b"{", self.t.fields.iter().zip(self.fields()), b"}", |out, (field, value)| {
                if how.names {
                    out.extend_from_slice(field.name.as_bytes());
                    out.push(b':');
                }
                value.show(out, how)
            }),
            Kind::Map => listed(out, b"map[", self.entries().into_iter(), b"]", |out, (key, value)| {
                key.show(out, how);
                out.push(b':');
                value.show(out, how)
            }),
            _ => unsettled(self.t.name),
        }
    }

    fn show_operand(self, out: &mut Vec<u8>, how: How) {
        if how.verb == b'T' {
            return How { verb: b's', ..how }.text(out, self.t.name.as_bytes());
        }
        if how.sharp && how.verb == b'v' {
            how.unsettled(self.t.name)
        }
        if self.t.kind != Kind::Pointer {
            return self.show(out, how);
        }
        if how.verb != b'v' || self.prints_itself() || !matches!(self.elem().kind, Kind::Struct | Kind::Slice | Kind::Array | Kind::Map) {
            how.unsettled(self.t.name)
        }
        let at = self.read::<*const u8>();
        if at.is_null() {
            return how.pad(out, b"<nil>");
        }
        out.push(b'&');
        Value { t: self.elem(), at }.show(out, how)
    }
}

fn unsettled(what: &str) -> ! {
    panic!("go2rust: gort::fmt can't print {what} as Go does. Go's own fmt can: add `var _ = fmt.Errorf` to this package's Go, and get go_fmt back as go2rust's README says")
}

fn listed<T>(out: &mut Vec<u8>, open: &[u8], items: impl Iterator<Item = T>, close: &[u8], mut show: impl FnMut(&mut Vec<u8>, T)) {
    out.extend_from_slice(open);
    for (i, item) in items.enumerate() {
        if i > 0 {
            out.push(b' ');
        }
        show(out, item);
    }
    out.extend_from_slice(close);
}

impl How {
    fn unsettled(self, what: &str) -> ! {
        unsettled(&format!("{what} with %{}{}", if self.sharp { "#" } else { "" }, self.verb as char))
    }

    fn pad(self, out: &mut Vec<u8>, text: &[u8]) {
        let missing = if self.width == 0 { 0 } else { self.width.saturating_sub(characters(text)) };
        if !self.minus {
            out.resize(out.len() + missing, if self.zero { b'0' } else { b' ' });
        }
        out.extend_from_slice(text);
        if self.minus {
            out.resize(out.len() + missing, b' ');
        }
    }

    fn signed(self, out: &mut Vec<u8>, negative: bool, text: &str) {
        let sign = if negative { "-" } else if self.plus { "+" } else if self.space { " " } else { "" };
        if self.zero && !self.minus && self.width > sign.len() {
            out.extend_from_slice(sign.as_bytes());
            How { width: self.width - sign.len(), ..self }.pad(out, text.as_bytes())
        } else {
            self.pad(out, [sign, text].concat().as_bytes())
        }
    }

    fn integer(self, out: &mut Vec<u8>, negative: bool, v: u64) {
        let mut digits = match self.verb {
            b'v' | b'd' => v.to_string(),
            b'b' => format!("{v:b}"),
            b'o' => format!("{v:o}"),
            b'x' => format!("{v:x}"),
            b'X' => format!("{v:X}"),
            b'c' => {
                let character = u32::try_from(v).ok().filter(|_| !negative).and_then(char::from_u32).unwrap_or(char::REPLACEMENT_CHARACTER);
                return self.pad(out, character.encode_utf8(&mut [0; 4]).as_bytes());
            }
            _ => self.unsettled("an integer"),
        };
        if self.precision == Some(0) && v == 0 {
            return How { zero: false, ..self }.pad(out, b"");
        }
        let signs = usize::from(negative || self.plus || self.space);
        let least = self.precision.unwrap_or(if self.zero && !self.minus { self.width.saturating_sub(signs) } else { 0 });
        digits.insert_str(0, &"0".repeat(least.saturating_sub(digits.len())));
        if self.sharp {
            let mark = match self.verb {
                b'b' => "0b",
                b'o' if !digits.starts_with('0') => "0",
                b'x' => "0x",
                b'X' => "0X",
                _ => "",
            };
            digits.insert_str(0, mark);
        }
        How { zero: false, ..self }.signed(out, negative, &digits)
    }

    fn float(self, out: &mut Vec<u8>, v: f64, narrow: bool) {
        if self.sharp || self.precision.is_some() && matches!(self.verb, b'v' | b'g' | b'G') || !b"vgGfFeE".contains(&self.verb) {
            self.unsettled("a float")
        }
        if !v.is_finite() {
            let text = if v.is_nan() { "NaN" } else { "Inf" };
            return How { zero: false, plus: self.plus || !(v.is_nan() || self.space), ..self }.signed(out, v < 0.0, text);
        }
        let magnitude = v.abs();
        let text = match self.verb {
            b'v' | b'g' | b'G' if narrow => crate::print::print_float32(magnitude as f32),
            b'v' | b'g' | b'G' => crate::print::print_float(magnitude),
            b'f' | b'F' => format!("{magnitude:.*}", self.precision.unwrap_or(6)),
            _ => with_exponent(&format!("{magnitude:.*e}", self.precision.unwrap_or(6))),
        };
        let text = if self.verb.is_ascii_uppercase() { text.to_uppercase() } else { text };
        self.signed(out, v.is_sign_negative(), &text)
    }

    fn text(self, out: &mut Vec<u8>, text: &[u8]) {
        if !matches!(self.verb, b'v' | b's' | b'x' | b'X') {
            self.unsettled("text")
        }
        if !matches!(self.verb, b'x' | b'X') {
            let shown = self.precision.and_then(|most| starts(text).nth(most)).unwrap_or(text.len());
            return self.pad(out, &text[..shown]);
        }
        let text = &text[..self.precision.unwrap_or(text.len()).min(text.len())];
        let mut hex = String::new();
        for (i, b) in text.iter().enumerate() {
            if self.space && i > 0 {
                hex.push(' ');
            }
            if self.sharp && (self.space || i == 0) {
                hex.push_str("0x");
            }
            hex.push_str(&format!("{b:02x}"));
        }
        let hex = if self.verb == b'X' { hex.to_uppercase() } else { hex };
        self.pad(out, hex.as_bytes())
    }
}

fn with_exponent(text: &str) -> String {
    let (digits, exponent) = text.split_once('e').expect("go2rust: a float in scientific notation has an exponent");
    let (sign, exponent) = exponent.strip_prefix('-').map_or(('+', exponent), |e| ('-', e));
    format!("{digits}e{sign}{exponent:0>2}")
}

fn starts(text: &[u8]) -> impl Iterator<Item = usize> + '_ {
    let mut next = 0;
    std::iter::from_fn(move || {
        let start = next;
        let rest = text.get(start..).filter(|rest| !rest.is_empty())?;
        next += crate::string::decode_rune(rest).1;
        Some(start)
    })
}

fn characters(text: &[u8]) -> usize {
    if text.is_ascii() { text.len() } else { starts(text).count() }
}

fn values(args: &Variadic<Iface>) -> impl Iterator<Item = Value> + '_ {
    args.0.as_slice().iter().map(|v| Value { t: v.ty().unwrap_or_else(|| unsettled("a nil interface")), at: v.value_addr() })
}

fn line(args: Variadic<Iface>) -> Vec<u8> {
    let mut out = Vec::new();
    listed(&mut out, b"", values(&args), b"\n", |out, v| v.show_operand(out, PLAIN));
    out
}

fn side_by_side(args: Variadic<Iface>) -> Vec<u8> {
    let mut out = Vec::new();
    let mut after_a_string = true;
    for v in values(&args) {
        let a_string = v.t.kind == Kind::String;
        if !after_a_string && !a_string {
            out.push(b' ');
        }
        v.show_operand(&mut out, PLAIN);
        after_a_string = a_string;
    }
    out
}

fn number(format: &mut std::iter::Peekable<std::slice::Iter<u8>>) -> Option<usize> {
    let mut n = None;
    while let Some(digit) = format.next_if(|b| b.is_ascii_digit()) {
        n = Some(n.unwrap_or(0) * 10 + usize::from(digit - b'0'));
    }
    n
}

fn formatted(format: GoString, args: Variadic<Iface>) -> Vec<u8> {
    let mut out = Vec::new();
    let mut args = values(&args);
    let mut format = format.as_bytes().iter().peekable();
    while let Some(&b) = format.next() {
        if b != b'%' {
            out.push(b);
            continue;
        }
        let mut how = PLAIN;
        while let Some(flag) = format.next_if(|b| b"-+# 0".contains(b)) {
            match flag {
                b'-' => how.minus = true,
                b'+' => how.plus = true,
                b'#' => how.sharp = true,
                b' ' => how.space = true,
                _ => how.zero = true,
            }
        }
        how.width = number(&mut format).unwrap_or(0);
        if format.next_if(|b| **b == b'.').is_some() {
            how.precision = Some(number(&mut format).unwrap_or(0));
        }
        how.verb = *format.next().unwrap_or_else(|| unsettled("a format that ends within a verb"));
        if how.verb == b'%' {
            out.push(b'%');
            continue;
        }
        if how.verb == b'v' && how.plus {
            (how.plus, how.names) = (false, true);
        }
        args.next().unwrap_or_else(|| unsettled("a format with more verbs than values")).show_operand(&mut out, how);
    }
    if args.next().is_some() {
        unsettled("a format with more values than verbs")
    }
    out
}

static THROUGH_OS: OnceLock<fn(Slice<u8>)> = OnceLock::new();

pub fn write_through_os(write: fn(Slice<u8>)) {
    THROUGH_OS.set(write).expect("go2rust: os starts once");
}

fn write(text: Vec<u8>) {
    static ONE_AT_A_TIME: AtomicU32 = AtomicU32::new(1);
    if let Some(through_os) = THROUGH_OS.get() {
        return through_os(Slice::from_vec(text));
    }
    crate::sema::acquire(&ONE_AT_A_TIME, false);
    crate::platform::write_stdout(&text);
    crate::sema::release(&ONE_AT_A_TIME, false);
}

pub fn Println(args: Variadic<Iface>) {
    write(line(args))
}

pub fn Print(args: Variadic<Iface>) {
    write(side_by_side(args))
}

pub fn Printf(format: GoString, args: Variadic<Iface>) {
    write(formatted(format, args))
}

pub fn Sprintln(args: Variadic<Iface>) -> GoString {
    GoString::from_vec(line(args))
}

pub fn Sprint(args: Variadic<Iface>) -> GoString {
    GoString::from_vec(side_by_side(args))
}

pub fn Sprintf(format: GoString, args: Variadic<Iface>) -> GoString {
    GoString::from_vec(formatted(format, args))
}
