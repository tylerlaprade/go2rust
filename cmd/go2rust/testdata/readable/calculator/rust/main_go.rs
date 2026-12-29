// Translated from Go by go2rust.

use super::*;
use go_fmt as fmt;
use go_strconv as strconv;
use go_strings as strings;
use gort::{prelude::*, Map, Slice};

#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Kind(pub u8);

pub const Number: Kind = Kind(0);
pub const Operator: Kind = Kind(1);
pub const Open: Kind = Kind(2);
pub const Close: Kind = Kind(3);
pub const End: Kind = Kind(4);

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Token {
    pub Kind: Kind,
    pub Text: GoString,
    pub At: isize,
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct SyntaxError {
    pub At: isize,
    pub Message: GoString,
}

pub trait SyntaxErrorMethods {
    fn Error(self) -> GoString;
}

impl SyntaxErrorMethods for Ptr<SyntaxError> {
    fn Error(self) -> GoString {
        fmt::Sprintf(
            "column %d: %s".into(),
            args![get!(self.At) + 1, get!(self.Message)],
        )
    }
}

#[repr(transparent)]
pub struct Node(pub NonEmpty);
impl Node {
    pub fn Eval(&self, a0_: Map<GoString, f64>) -> f64 {
        let f_ = self
            .0
            .method::<fn(gort::Receiver, Map<GoString, f64>) -> f64>(0);
        f_(self.0.receiver(), a0_)
    }
    pub fn String(&self) -> GoString {
        let f_ = self.0.method::<fn(gort::Receiver) -> GoString>(1);
        f_(self.0.receiver())
    }
}

#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Literal(pub f64);

#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Variable(pub GoString);

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Binary {
    pub Op: u8,
    pub Left: Node,
    pub Right: Node,
}

impl Literal {
    pub fn Eval(self, _unused1: Map<GoString, f64>) -> f64 {
        self.0
    }
}

impl Variable {
    pub fn Eval(self, vars: Map<GoString, f64>) -> f64 {
        get!(vars[self.0])
    }
}

pub trait BinaryMethods {
    fn Eval(self, vars: Map<GoString, f64>) -> f64;
    fn String(self) -> GoString;
}

impl BinaryMethods for Ptr<Binary> {
    fn Eval(self, vars: Map<GoString, f64>) -> f64 {
        let (left, right) = (get!(self.Left).Eval(vars), get!(self.Right).Eval(vars));
        match get!(self.Op) {
            b'+' => return left + right,
            b'-' => return left - right,
            b'*' => return left * right,
            b'/' => return go_div(left, right),
            _ => {}
        }
        panic("unknown operator " + GoString::from_rune(get!(self.Op) as i64));
    }

    fn String(self) -> GoString {
        fmt::Sprintf(
            "(%v %c %v)".into(),
            variadic![
                get!(self.Left).to_any(),
                Iface::new(get!(self.Op)),
                get!(self.Right).to_any()
            ],
        )
    }
}

impl Literal {
    pub fn String(self) -> GoString {
        strconv::FormatFloat(self.0, b'g', -1, 64)
    }
}

impl Variable {
    pub fn String(self) -> GoString {
        self.0
    }
}

pub fn tokenize(input: GoString) -> Slice<Token> {
    let mut tokens: Slice<Token> = nil();
    {
        let mut i: isize = 0;
        while i < input.len() {
            let start = i;
            {
                let c = get!(input[i]);
                if c == b' ' {
                    i += 1;
                    continue;
                } else if strings::IndexByte("+-*/".into(), c) >= 0 {
                    i += 1;
                    tokens = tokens.append(&[Token {
                        Kind: Operator,
                        Text: input.part(start..i),
                        At: start,
                    }]);
                } else if c == b'(' {
                    i += 1;
                    tokens = tokens.append(&[Token {
                        Kind: Open,
                        Text: "(".into(),
                        At: start,
                    }]);
                } else if c == b')' {
                    i += 1;
                    tokens = tokens.append(&[Token {
                        Kind: Close,
                        Text: ")".into(),
                        At: start,
                    }]);
                } else {
                    while i < input.len()
                        && !strings::ContainsRune(" +-*/()".into(), get!(input[i]) as i32)
                    {
                        i += 1;
                    }
                    tokens = tokens.append(&[Token {
                        Kind: Number,
                        Text: input.part(start..i),
                        At: start,
                    }]);
                }
            }
        }
    }
    tokens.append(&[Token {
        Kind: End,
        At: input.len(),
        ..Zero::zero()
    }])
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Parser {
    pub tokens: Slice<Token>,
    pub pos: isize,
}

pub trait ParserMethods {
    fn next(self) -> Token;
    fn expression(self, least: isize) -> (Node, error);
    fn operand(self) -> (Node, error);
}

impl ParserMethods for Ptr<Parser> {
    fn next(self) -> Token {
        let token = get!(self.tokens[get!(self.pos)]);
        if token.Kind != End {
            set!(self.pos += 1);
        }
        token
    }

    /// expression parses operators that bind at least as tightly as least.
    fn expression(self, least: isize) -> (Node, error) {
        let (mut left, err) = self.operand();
        if err != nil() {
            return (nil(), err);
        }
        loop {
            let token = get!(self.tokens[get!(self.pos)]);
            let rank = get!(precedence[token.Text]);
            if token.Kind != Operator || rank < least {
                return (left, nil());
            }
            self.next();
            // rank+1 makes operators of equal rank group to the left.
            let (right, err) = self.expression(rank + 1);
            if err != nil() {
                return (nil(), err);
            }
            left = Node::of(Ptr::new(Binary {
                Op: get!((token.Text)[0]),
                Left: left,
                Right: right,
            }));
        }
    }

    fn operand(self) -> (Node, error) {
        {
            let token = self.next();
            let tag1 = token.Kind;
            if tag1 == Number {
                {
                    let (value, err) = strconv::ParseFloat(token.Text, 64);
                    if err == nil() {
                        return (Node::of(Literal(value)), nil());
                    }
                }
                (Node::of(Variable(token.Text)), nil())
            } else if tag1 == Open {
                let (inner, err) = self.expression(1);
                if err != nil() {
                    return (nil(), err);
                }
                {
                    let closing = self.next();
                    if closing.Kind != Close {
                        return (
                            nil(),
                            error::of(Ptr::new(SyntaxError {
                                At: closing.At,
                                Message: "expected )".into(),
                            })),
                        );
                    }
                }
                (inner, nil())
            } else {
                (
                    nil(),
                    error::of(Ptr::new(SyntaxError {
                        At: token.At,
                        Message: fmt::Sprintf("unexpected %q".into(), args![token.Text]),
                    })),
                )
            }
        }
    }
}

pub static precedence: Global<Map<GoString, isize>> = Global::new();
pub(crate) fn init_precedence_() {
    precedence.store(Map::from(vec![
        (GoString::lit("+"), 1isize),
        ("-".into(), 1),
        ("*".into(), 2),
        ("/".into(), 2),
    ]));
}

pub fn parse(input: GoString) -> (Node, error) {
    let p = Ptr::new(Parser {
        tokens: tokenize(input),
        ..Zero::zero()
    });
    let (node, mut err) = p.expression(1);
    if err == nil() && get!(p.tokens[get!(p.pos)].Kind) != End {
        err = error::of(Ptr::new(SyntaxError {
            At: get!(p.tokens[get!(p.pos)].At),
            Message: "trailing input".into(),
        }));
    }
    (node, err)
}

pub fn main_go() {
    let vars: Map<GoString, f64> =
        Map::from(vec![(GoString::lit("x"), 4.0f64), ("rate".into(), 0.5)]);
    for (_, input) in Slice::from(vec![
        GoString::lit("1 + 2 * 3"),
        "(1 + 2) * x - 10 / 4".into(),
        "x * rate / 0".into(),
        "2 * (3 + ".into(),
        "7 )".into(),
    ])
    .range()
    {
        let (node, err) = parse(input);
        if err != nil() {
            fmt::Printf(
                "%-22s %v\n".into(),
                variadic![Iface::new(input), err.to_any()],
            );
            continue;
        }
        fmt::Printf(
            "%-22s %v = %g\n".into(),
            variadic![
                Iface::new(input),
                node.to_any(),
                Iface::new(node.Eval(vars))
            ],
        );
    }
}
