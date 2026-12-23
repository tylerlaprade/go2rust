// Translated from Go by go2rust.
#![allow(
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    unused_mut,
    unused_variables,
    unused_parens,
    unreachable_code,
    arithmetic_overflow,
    unconditional_panic,
    dead_code,
    unused_imports,
    clippy::all
)]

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
        return {
            let a1 = Iface::new((e.with(|v_| v_.At) + 1isize));
            let a2 = Iface::new(e.with(|v_| v_.Message));
            fmt::Sprintf(
                GoString::lit("column %d: %s"),
                Variadic(gort::Slice::from(vec![a1, a2])),
            )
        };
    }
}

#[repr(transparent)]
pub struct Node(pub NonEmpty);
impl Node {
    pub fn Eval(this_: &NonEmpty, a0_: gort::Map<GoString, f64>) -> f64 {
        let f_ = this_.method::<fn(&gort::Val, gort::Map<GoString, f64>) -> f64>(0);
        f_(this_.val(), a0_)
    }
    pub fn String(this_: &NonEmpty) -> GoString {
        let f_ = this_.method::<fn(&gort::Val) -> GoString>(1);
        f_(this_.val())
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
        return vars.get(&self.0);
    }
}

impl Binary {
    pub fn Eval(mut n: Ptr<Binary>, mut vars: gort::Map<GoString, f64>) -> f64 {
        let v1 = Node::Eval(&n.with(|v_| v_.Left), vars);
        let v2 = Node::Eval(&n.with(|v_| v_.Right), vars);
        let mut left: f64 = v1;
        let mut right: f64 = v2;
        {
            let tag3 = n.with(|v_| v_.Op);
            if tag3 == 43u8 {
                return (left + right);
            } else if tag3 == 45u8 {
                return (left - right);
            } else if tag3 == 42u8 {
                return (left * right);
            } else if tag3 == 47u8 {
                return go_div(left, right);
            }
        }
        go_panic(Iface::new(
            (GoString::lit("unknown operator ") + GoString::from_rune(n.with(|v_| v_.Op) as i64)),
        ));
    }
}

impl Literal {
    pub fn String(mut self) -> GoString {
        return strconv::FormatFloat(self.0, 103u8, (-1isize), 64isize);
    }
}

impl Variable {
    pub fn String(mut self) -> GoString {
        return self.0;
    }
}

impl Binary {
    pub fn String(mut n: Ptr<Binary>) -> GoString {
        return {
            let a1 = n.with(|v_| v_.Left).to_any();
            let a2 = Iface::new(n.with(|v_| v_.Op));
            let a3 = n.with(|v_| v_.Right).to_any();
            fmt::Sprintf(
                GoString::lit("(%v %c %v)"),
                Variadic(gort::Slice::from(vec![a1, a2, a3])),
            )
        };
    }
}

pub fn tokenize(mut input: GoString) -> gort::Slice<Token> {
    let mut tokens: gort::Slice<Token> = <gort::Slice<Token> as Zero>::zero();
    {
        let mut i: isize = 0isize;
        'loop_1: while i < input.len() {
            let mut start: isize = i;
            {
                let mut c: u8 = input.byte_at(i);
                if (c == 32u8) {
                    i = (i + 1isize);
                    continue 'loop_1;
                } else if (strings::IndexByte(GoString::lit("+-*/"), c) >= 0isize) {
                    i = (i + 1isize);
                    tokens = {
                        let a1 = Token {
                            Kind: Operator,
                            Text: input.substr(Some(start), Some(i)),
                            At: start,
                        };
                        tokens.append(&[a1])
                    };
                } else if (c == 40u8) {
                    i = (i + 1isize);
                    tokens = {
                        let a2 = Token {
                            Kind: Open,
                            Text: GoString::lit("("),
                            At: start,
                        };
                        tokens.append(&[a2])
                    };
                } else if (c == 41u8) {
                    i = (i + 1isize);
                    tokens = {
                        let a3 = Token {
                            Kind: Close,
                            Text: GoString::lit(")"),
                            At: start,
                        };
                        tokens.append(&[a3])
                    };
                } else {
                    {
                        while (i < input.len())
                            && !strings::ContainsRune(
                                GoString::lit(" +-*/()"),
                                (input.byte_at(i) as i32),
                            )
                        {
                            i = (i + 1isize);
                        }
                    }
                    tokens = {
                        let a4 = Token {
                            Kind: Number,
                            Text: input.substr(Some(start), Some(i)),
                            At: start,
                        };
                        tokens.append(&[a4])
                    };
                }
            }
        }
    }
    return {
        let a5 = Token {
            Kind: End,
            At: input.len(),
            ..Zero::zero()
        };
        tokens.append(&[a5])
    };
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Parser {
    pub tokens: gort::Slice<Token>,
    pub pos: isize,
}

impl Parser {
    pub fn next(mut p: Ptr<Parser>) -> Token {
        let mut token: Token = {
            let t1 = p.with(|v_| v_.tokens);
            let t2 = p.with(|v_| v_.pos);
            t1.get(t2)
        };
        if token.Kind != End {
            {
                let value = (p.with(|v_| v_.pos) + 1isize);
                p.with_mut(|v_| v_.pos = value);
            }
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
                let mut token: Token = {
                    let t1 = p.with(|v_| v_.tokens);
                    let t2 = p.with(|v_| v_.pos);
                    t1.get(t2)
                };
                let mut rank: isize = precedence().load().get(&token.Text);
                if (token.Kind != Operator) || (rank < least) {
                    return (left, <error as Zero>::zero());
                }
                Parser::next(p);
                // rank+1 makes operators of equal rank group to the left.
                let (mut right, mut err): (Node, error) = Parser::expression(p, (rank + 1isize));
                if !err.is_nil() {
                    return (<Node as Zero>::zero(), err);
                }
                left = Iface::new(Ptr::new(Binary {
                    Op: token.Text.byte_at(0isize),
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
                        Message: fmt::Sprintf(
                            GoString::lit("unexpected %q"),
                            Variadic(gort::Slice::from(vec![Iface::new(token.Text)])),
                        ),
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
    if err.is_nil()
        && ({
            let t1 = p.with(|v_| v_.tokens);
            let t2 = p.with(|v_| v_.pos);
            t1.elem_ptr(t2).with(|v_| v_.Kind)
        } != End)
    {
        err = Iface::new(Ptr::new(SyntaxError {
            At: {
                let t3 = p.with(|v_| v_.tokens);
                let t4 = p.with(|v_| v_.pos);
                t3.elem_ptr(t4).with(|v_| v_.At)
            },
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
    for (k1, v2) in gort::Slice::from(vec![
        GoString::lit("1 + 2 * 3"),
        GoString::lit("(1 + 2) * x - 10 / 4"),
        GoString::lit("x * rate / 0"),
        GoString::lit("2 * (3 + "),
        GoString::lit("7 )"),
    ])
    .range()
    {
        let mut input: GoString = v2;
        let (mut node, mut err): (Node, error) = parse(input);
        if !err.is_nil() {
            fmt::Printf(
                GoString::lit("%-22s %v\n"),
                Variadic(gort::Slice::from(vec![Iface::new(input), err.to_any()])),
            );
            continue;
        }
        fmt::Printf(
            GoString::lit("%-22s %v = %g\n"),
            Variadic(gort::Slice::from(vec![
                Iface::new(input),
                node.to_any(),
                Iface::new(Node::Eval(&node, vars)),
            ])),
        );
    }
}

go_metadata! {
    newtype Kind("main.Kind", "main", 1, comparable, Uint8)
    u8, compare, order, number, integer => gort::Parts::None;
}

go_metadata! {
    struct Token("main.Token", "main", 32, comparable) {
        exported Kind: Kind,
        exported Text: GoString,
        exported At: isize,
    }
}

go_metadata! {
    struct SyntaxError("main.SyntaxError", "main", 24, comparable) {
        exported At: isize,
        exported Message: GoString,
    }
    pointer Error() -> GoString = "Error() string";
}

go_metadata! {
    interface Node("main.Node", "main", NonEmpty) {
        "Eval(map[string]float64) float64" => gort::Func<dyn Fn(gort::Map<GoString, f64>) -> f64 + Send + Sync>,
        "String() string" => gort::Func<dyn Fn() -> GoString + Send + Sync>,
    }
}

go_metadata! {
    newtype Literal("main.Literal", "main", 8, comparable, Float64)
    f64, compare, order, number => gort::Parts::None;
    value Eval(a0_: gort::Map<GoString, f64>) -> f64 = "Eval(map[string]float64) float64";
    value String() -> GoString = "String() string";
}

go_metadata! {
    newtype Variable("main.Variable", "main", 16, comparable, String)
    GoString, compare, order => gort::Parts::None;
    value Eval(a0_: gort::Map<GoString, f64>) -> f64 = "Eval(map[string]float64) float64";
    value String() -> GoString = "String() string";
}

go_metadata! {
    struct Binary("main.Binary", "main", 40, comparable) {
        exported Op: u8,
        exported Left: Node,
        exported Right: Node,
    }
    pointer Eval(a0_: gort::Map<GoString, f64>) -> f64 = "Eval(map[string]float64) float64";
    pointer String() -> GoString = "String() string";
}

go_metadata! {
    struct Parser("main.Parser", "main", 32, plain) {
        private tokens: gort::Slice<Token>,
        private pos: isize,
    }
    pointer expression(a0_: isize) -> (Node, error) = "main.expression(int) (main.Node, error)";
    pointer next() -> Token = "main.next() main.Token";
    pointer operand() -> (Node, error) = "main.operand() (main.Node, error)";
}
