// Translated from Go by go2rust.

use super::*;
use go_fmt as fmt;
use go_strconv as strconv;
use go_strings as strings;
use gort::prelude::*;

#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Kind(pub u8);

pub const Number: Kind = Kind(0u8);
pub const Operator: Kind = Kind(1u8);
pub const Open: Kind = Kind(2u8);
pub const Close: Kind = Kind(3u8);
pub const End: Kind = Kind(4u8);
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

impl SyntaxError {
    pub fn Error(mut e: Ptr<SyntaxError>) -> GoString {
        return fmt::Sprintf(
            GoString::lit("column %d: %s"),
            args![(get!(e.At) + 1isize), get!(e.Message)],
        );
    }
}

#[repr(transparent)]
pub struct Node(pub NonEmpty);
impl Node {
    pub fn Eval(this_: &NonEmpty, a0_: gort::Map<GoString, f64>) -> f64 {
        let f_ = this_.method::<fn(gort::Receiver, gort::Map<GoString, f64>) -> f64>(0);
        f_(this_.receiver(), a0_)
    }
    pub fn String(this_: &NonEmpty) -> GoString {
        let f_ = this_.method::<fn(gort::Receiver) -> GoString>(1);
        f_(this_.receiver())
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
    pub fn Eval(mut self, mut _unused1: gort::Map<GoString, f64>) -> f64 {
        return self.0;
    }
}

impl Variable {
    pub fn Eval(mut self, mut vars: gort::Map<GoString, f64>) -> f64 {
        return get!(vars[self.0]);
    }
}

impl Binary {
    pub fn Eval(mut n: Ptr<Binary>, mut vars: gort::Map<GoString, f64>) -> f64 {
        let (mut left, mut right): (f64, f64) = (
            Node::Eval(&get!(n.Left), vars),
            Node::Eval(&get!(n.Right), vars),
        );
        {
            let tag1 = get!(n.Op);
            if tag1 == 43u8 {
                return left + right;
            } else if tag1 == 45u8 {
                return left - right;
            } else if tag1 == 42u8 {
                return left * right;
            } else if tag1 == 47u8 {
                return go_div(left, right);
            }
        }
        go_panic(Iface::new(
            (GoString::lit("unknown operator ") + GoString::from_rune(get!(n.Op) as i64)),
        ));
    }
}

impl Literal {
    pub fn String(mut self) -> GoString {
        return strconv::FormatFloat(self.0, 103u8, -1isize, 64isize);
    }
}

impl Variable {
    pub fn String(mut self) -> GoString {
        return self.0;
    }
}

impl Binary {
    pub fn String(mut n: Ptr<Binary>) -> GoString {
        return fmt::Sprintf(
            GoString::lit("(%v %c %v)"),
            variadic![
                get!(n.Left).to_any(),
                Iface::new(get!(n.Op)),
                get!(n.Right).to_any()
            ],
        );
    }
}

pub fn tokenize(mut input: GoString) -> gort::Slice<Token> {
    let mut tokens: gort::Slice<Token> = <gort::Slice<Token> as Zero>::zero();
    {
        let mut i: isize = 0isize;
        'loop_1: while i < input.len() {
            let mut start: isize = i;
            {
                let mut c: u8 = get!(input[i]);
                if (c == 32u8) {
                    i += 1isize;
                    continue 'loop_1;
                } else if (strings::IndexByte(GoString::lit("+-*/"), c) >= 0isize) {
                    i += 1isize;
                    tokens = tokens.append(&[Token {
                        Kind: Operator,
                        Text: input.substr(Some(start), Some(i)),
                        At: start,
                    }]);
                } else if (c == 40u8) {
                    i += 1isize;
                    tokens = tokens.append(&[Token {
                        Kind: Open,
                        Text: GoString::lit("("),
                        At: start,
                    }]);
                } else if (c == 41u8) {
                    i += 1isize;
                    tokens = tokens.append(&[Token {
                        Kind: Close,
                        Text: GoString::lit(")"),
                        At: start,
                    }]);
                } else {
                    {
                        while (i < input.len())
                            && !strings::ContainsRune(
                                GoString::lit(" +-*/()"),
                                get!(input[i]) as i32,
                            )
                        {
                            i += 1isize;
                        }
                    }
                    tokens = tokens.append(&[Token {
                        Kind: Number,
                        Text: input.substr(Some(start), Some(i)),
                        At: start,
                    }]);
                }
            }
        }
    }
    return tokens.append(&[Token {
        Kind: End,
        At: input.len(),
        ..Zero::zero()
    }]);
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Parser {
    pub tokens: gort::Slice<Token>,
    pub pos: isize,
}

impl Parser {
    pub fn next(mut p: Ptr<Parser>) -> Token {
        let mut token: Token = get!(p.tokens[get!(p.pos)]);
        if token.Kind != End {
            set!(p.pos += 1isize);
        }
        return token;
    }
}

pub fn precedence() -> Ptr<gort::Map<GoString, isize>> {
    static V: std::sync::OnceLock<Ptr<gort::Map<GoString, isize>>> = std::sync::OnceLock::new();
    *V.get_or_init(|| Ptr::<gort::Map<GoString, isize>>::new_zero())
}
pub(crate) fn init_precedence_() {
    precedence().store(gort::Map::from(vec![
        (GoString::lit("+"), 1isize),
        (GoString::lit("-"), 1isize),
        (GoString::lit("*"), 2isize),
        (GoString::lit("/"), 2isize),
    ]));
}

impl Parser {
    /// expression parses operators that bind at least as tightly as least.
    pub fn expression(mut p: Ptr<Parser>, mut least: isize) -> (Node, error) {
        let (mut left, mut err): (Node, error) = Parser::operand(p);
        if !err.is_nil() {
            return (<Node as Zero>::zero(), err);
        }
        {
            loop {
                let mut token: Token = get!(p.tokens[get!(p.pos)]);
                let mut rank: isize = get!(precedence()[token.Text]);
                if (token.Kind != Operator) || (rank < least) {
                    return (left, <error as Zero>::zero());
                }
                Parser::next(p);
                // rank+1 makes operators of equal rank group to the left.
                let (mut right, mut err): (Node, error) = Parser::expression(p, rank + 1isize);
                if !err.is_nil() {
                    return (<Node as Zero>::zero(), err);
                }
                left = Iface::new(Ptr::new(Binary {
                    Op: get!((token.Text)[0isize]),
                    Left: left,
                    Right: right,
                }))
                .to::<Node>();
            }
        }
        unreachable!("go2rust: missing return")
    }
}

impl Parser {
    pub fn operand(mut p: Ptr<Parser>) -> (Node, error) {
        {
            let mut token: Token = Parser::next(p);
            let tag1 = token.Kind;
            if tag1 == Number {
                {
                    let (mut value, mut err): (f64, error) =
                        strconv::ParseFloat(token.Text, 64isize);
                    if err.is_nil() {
                        return (
                            Iface::new(Literal(value)).to::<Node>(),
                            <error as Zero>::zero(),
                        );
                    }
                }
                return (
                    Iface::new(Variable(token.Text)).to::<Node>(),
                    <error as Zero>::zero(),
                );
            } else if tag1 == Open {
                let (mut inner, mut err): (Node, error) = Parser::expression(p, 1isize);
                if !err.is_nil() {
                    return (<Node as Zero>::zero(), err);
                }
                {
                    let mut closing: Token = Parser::next(p);
                    if closing.Kind != Close {
                        return (
                            <Node as Zero>::zero(),
                            Iface::new(Ptr::new(SyntaxError {
                                At: closing.At,
                                Message: GoString::lit("expected )"),
                            }))
                            .to::<error>(),
                        );
                    }
                }
                return (inner, <error as Zero>::zero());
            } else {
                return (
                    <Node as Zero>::zero(),
                    Iface::new(Ptr::new(SyntaxError {
                        At: token.At,
                        Message: fmt::Sprintf(GoString::lit("unexpected %q"), args![token.Text]),
                    }))
                    .to::<error>(),
                );
            }
        }
        unreachable!("go2rust: missing return")
    }
}

pub fn parse(mut input: GoString) -> (Node, error) {
    let mut p: Ptr<Parser> = Ptr::new(Parser {
        tokens: tokenize(input),
        ..Zero::zero()
    });
    let (mut node, mut err): (Node, error) = Parser::expression(p, 1isize);
    if err.is_nil() && (get!(p.tokens[get!(p.pos)].Kind) != End) {
        err = Iface::new(Ptr::new(SyntaxError {
            At: get!(p.tokens[get!(p.pos)].At),
            Message: GoString::lit("trailing input"),
        }))
        .to::<error>();
    }
    return (node, err);
}

pub fn main_go() {
    let mut vars: gort::Map<GoString, f64> = gort::Map::from(vec![
        (GoString::lit("x"), 4.0f64),
        (GoString::lit("rate"), 0.5f64),
    ]);
    for (_, mut input) in gort::Slice::from(vec![
        GoString::lit("1 + 2 * 3"),
        GoString::lit("(1 + 2) * x - 10 / 4"),
        GoString::lit("x * rate / 0"),
        GoString::lit("2 * (3 + "),
        GoString::lit("7 )"),
    ])
    .range()
    {
        let (mut node, mut err): (Node, error) = parse(input);
        if !err.is_nil() {
            fmt::Printf(
                GoString::lit("%-22s %v\n"),
                variadic![Iface::new(input), err.to_any()],
            );
            continue;
        }
        fmt::Printf(
            GoString::lit("%-22s %v = %g\n"),
            variadic![
                Iface::new(input),
                node.to_any(),
                Iface::new(Node::Eval(&node, vars))
            ],
        );
    }
}
