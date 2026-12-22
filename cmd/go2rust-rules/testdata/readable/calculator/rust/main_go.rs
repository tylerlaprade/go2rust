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
                Variadic(Slice::from(vec![a1, a2])),
            )
        };
    }
}

#[repr(transparent)]
pub struct Node(pub NonEmpty);
impl Node {
    pub fn Eval(this: &NonEmpty, a0: Map<GoString, f64>) -> f64 {
        let f = this.method::<fn(&gort::Val, Map<GoString, f64>) -> f64>(0);
        f(this.val(), a0)
    }
    pub fn String_(this: &NonEmpty) -> GoString {
        let f = this.method::<fn(&gort::Val) -> GoString>(1);
        f(this.val())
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
    pub fn Eval(mut self, mut _unused1: Map<GoString, f64>) -> f64 {
        return self.0;
    }
}

impl Variable {
    pub fn Eval(mut self, mut vars: Map<GoString, f64>) -> f64 {
        return vars.get(&self.0);
    }
}

impl Binary {
    pub fn Eval(mut n: Ptr<Binary>, mut vars: Map<GoString, f64>) -> f64 {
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
    pub fn String_(mut self) -> GoString {
        return strconv::FormatFloat(self.0, 103u8, (-1isize), 64isize);
    }
}

impl Variable {
    pub fn String_(mut self) -> GoString {
        return self.0;
    }
}

impl Binary {
    pub fn String_(mut n: Ptr<Binary>) -> GoString {
        return {
            let a1 = n.with(|v_| v_.Left).to_any();
            let a2 = Iface::new(n.with(|v_| v_.Op));
            let a3 = n.with(|v_| v_.Right).to_any();
            fmt::Sprintf(
                GoString::lit("(%v %c %v)"),
                Variadic(Slice::from(vec![a1, a2, a3])),
            )
        };
    }
}

pub fn tokenize(mut input: GoString) -> Slice<Token> {
    let mut tokens: Slice<Token> = <Slice<Token> as Zero>::zero();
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
    pub tokens: Slice<Token>,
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

pub fn precedence() -> Ptr<Map<GoString, isize>> {
    static V: std::sync::OnceLock<Ptr<Map<GoString, isize>>> = std::sync::OnceLock::new();
    *V.get_or_init(|| Ptr::<Map<GoString, isize>>::new_zero())
}
pub(crate) fn init_precedence() {
    precedence().store(Map::from(vec![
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
                            Variadic(Slice::from(vec![Iface::new(token.Text)])),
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
    let mut vars: Map<GoString, f64> = Map::from(vec![
        (GoString::lit("x"), 4.0f64),
        (GoString::lit("rate"), 0.5f64),
    ]);
    for (k1, v2) in Slice::from(vec![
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
                Variadic(Slice::from(vec![Iface::new(input), err.to_any()])),
            );
            continue;
        }
        fmt::Printf(
            GoString::lit("%-22s %v = %g\n"),
            Variadic(Slice::from(vec![
                Iface::new(input),
                node.to_any(),
                Iface::new(Node::Eval(&node, vars)),
            ])),
        );
    }
}

go_newtype!(Kind, u8, compare, order, number, integer);
impl GoType for Kind {
    fn go_type() -> &'static gort::Type {
        gort::describe_comparable::<Self>(
            "main.Kind",
            "main",
            gort::Kind::Uint8,
            1,
            || vec![],
            gort::Parts::None,
        )
    }
    fn ptr_methods() -> Vec<gort::Method> {
        vec![]
    }
}

go_struct!(Token { Kind, Text, At } compare { Kind: Kind, Text: GoString, At: isize });
impl GoType for Token {
    fn go_type() -> &'static gort::Type {
        gort::describe_comparable::<Self>(
            "main.Token",
            "main",
            gort::Kind::Struct,
            32,
            || vec![],
            gort::Parts::Struct(|| {
                vec![
                    gort::Field::new::<Kind>(
                        "Kind",
                        std::mem::offset_of!(Self, Kind),
                        true,
                        false,
                        "",
                    ),
                    gort::Field::new::<GoString>(
                        "Text",
                        std::mem::offset_of!(Self, Text),
                        true,
                        false,
                        "",
                    ),
                    gort::Field::new::<isize>(
                        "At",
                        std::mem::offset_of!(Self, At),
                        true,
                        false,
                        "",
                    ),
                ]
            }),
        )
    }
    fn ptr_methods() -> Vec<gort::Method> {
        vec![]
    }
}

go_struct!(SyntaxError { At, Message } compare { At: isize, Message: GoString });
impl GoType for SyntaxError {
    fn go_type() -> &'static gort::Type {
        gort::describe_comparable::<Self>(
            "main.SyntaxError",
            "main",
            gort::Kind::Struct,
            24,
            || vec![],
            gort::Parts::Struct(|| {
                vec![
                    gort::Field::new::<isize>(
                        "At",
                        std::mem::offset_of!(Self, At),
                        true,
                        false,
                        "",
                    ),
                    gort::Field::new::<GoString>(
                        "Message",
                        std::mem::offset_of!(Self, Message),
                        true,
                        false,
                        "",
                    ),
                ]
            }),
        )
    }
    fn ptr_methods() -> Vec<gort::Method> {
        vec![gort::Method::of::<Ptr<Self>, _>(
            "Error() string",
            __SyntaxError_ptr_Error as fn(&gort::Val) -> GoString,
        )]
    }
}
fn __SyntaxError_ptr_Error(r: &gort::Val) -> GoString {
    SyntaxError::Error(*r.downcast_ref::<Ptr<SyntaxError>>().unwrap())
}

go_interface!(Node: NonEmpty);
impl GoType for Node {
    fn go_type() -> &'static gort::Type {
        gort::describe_interface::<Self>(
            "main.Node",
            "main",
            &["Eval(map[string]float64) float64", "String() string"],
            || {
                vec![
                    <Func<dyn Fn(Map<GoString, f64>) -> f64 + Send + Sync> as GoType>::go_type,
                    <Func<dyn Fn() -> GoString + Send + Sync> as GoType>::go_type,
                ]
            },
        )
    }
}

go_newtype!(Literal, f64, compare, order, number);
impl GoType for Literal {
    fn go_type() -> &'static gort::Type {
        gort::describe_comparable::<Self>(
            "main.Literal",
            "main",
            gort::Kind::Float64,
            8,
            || {
                vec![
                    gort::Method::of::<Self, _>(
                        "Eval(map[string]float64) float64",
                        __Literal_Eval as fn(&gort::Val, Map<GoString, f64>) -> f64,
                    ),
                    gort::Method::of::<Self, _>(
                        "String() string",
                        __Literal_String as fn(&gort::Val) -> GoString,
                    ),
                ]
            },
            gort::Parts::None,
        )
    }
    fn ptr_methods() -> Vec<gort::Method> {
        vec![
            gort::Method::of::<Ptr<Self>, _>(
                "Eval(map[string]float64) float64",
                __Literal_ptr_Eval as fn(&gort::Val, Map<GoString, f64>) -> f64,
            ),
            gort::Method::of::<Ptr<Self>, _>(
                "String() string",
                __Literal_ptr_String as fn(&gort::Val) -> GoString,
            ),
        ]
    }
}
fn __Literal_Eval(r: &gort::Val, a0: Map<GoString, f64>) -> f64 {
    Literal::Eval(*r.downcast_ref::<Literal>().unwrap(), a0)
}
fn __Literal_String(r: &gort::Val) -> GoString {
    Literal::String_(*r.downcast_ref::<Literal>().unwrap())
}
fn __Literal_ptr_Eval(r: &gort::Val, a0: Map<GoString, f64>) -> f64 {
    Literal::Eval(
        (*r.downcast_ref::<Ptr<Literal>>().unwrap()).load_receiver("main.Literal.Eval", "Literal"),
        a0,
    )
}
fn __Literal_ptr_String(r: &gort::Val) -> GoString {
    Literal::String_(
        (*r.downcast_ref::<Ptr<Literal>>().unwrap())
            .load_receiver("main.Literal.String", "Literal"),
    )
}

go_newtype!(Variable, GoString, compare, order);
impl GoType for Variable {
    fn go_type() -> &'static gort::Type {
        gort::describe_comparable::<Self>(
            "main.Variable",
            "main",
            gort::Kind::String,
            16,
            || {
                vec![
                    gort::Method::of::<Self, _>(
                        "Eval(map[string]float64) float64",
                        __Variable_Eval as fn(&gort::Val, Map<GoString, f64>) -> f64,
                    ),
                    gort::Method::of::<Self, _>(
                        "String() string",
                        __Variable_String as fn(&gort::Val) -> GoString,
                    ),
                ]
            },
            gort::Parts::None,
        )
    }
    fn ptr_methods() -> Vec<gort::Method> {
        vec![
            gort::Method::of::<Ptr<Self>, _>(
                "Eval(map[string]float64) float64",
                __Variable_ptr_Eval as fn(&gort::Val, Map<GoString, f64>) -> f64,
            ),
            gort::Method::of::<Ptr<Self>, _>(
                "String() string",
                __Variable_ptr_String as fn(&gort::Val) -> GoString,
            ),
        ]
    }
}
fn __Variable_Eval(r: &gort::Val, a0: Map<GoString, f64>) -> f64 {
    Variable::Eval(*r.downcast_ref::<Variable>().unwrap(), a0)
}
fn __Variable_String(r: &gort::Val) -> GoString {
    Variable::String_(*r.downcast_ref::<Variable>().unwrap())
}
fn __Variable_ptr_Eval(r: &gort::Val, a0: Map<GoString, f64>) -> f64 {
    Variable::Eval(
        (*r.downcast_ref::<Ptr<Variable>>().unwrap())
            .load_receiver("main.Variable.Eval", "Variable"),
        a0,
    )
}
fn __Variable_ptr_String(r: &gort::Val) -> GoString {
    Variable::String_(
        (*r.downcast_ref::<Ptr<Variable>>().unwrap())
            .load_receiver("main.Variable.String", "Variable"),
    )
}

go_struct!(Binary { Op, Left, Right } compare { Op: u8, Left: Node, Right: Node });
impl GoType for Binary {
    fn go_type() -> &'static gort::Type {
        gort::describe_comparable::<Self>(
            "main.Binary",
            "main",
            gort::Kind::Struct,
            40,
            || vec![],
            gort::Parts::Struct(|| {
                vec![
                    gort::Field::new::<u8>("Op", std::mem::offset_of!(Self, Op), true, false, ""),
                    gort::Field::new::<Node>(
                        "Left",
                        std::mem::offset_of!(Self, Left),
                        true,
                        false,
                        "",
                    ),
                    gort::Field::new::<Node>(
                        "Right",
                        std::mem::offset_of!(Self, Right),
                        true,
                        false,
                        "",
                    ),
                ]
            }),
        )
    }
    fn ptr_methods() -> Vec<gort::Method> {
        vec![
            gort::Method::of::<Ptr<Self>, _>(
                "Eval(map[string]float64) float64",
                __Binary_ptr_Eval as fn(&gort::Val, Map<GoString, f64>) -> f64,
            ),
            gort::Method::of::<Ptr<Self>, _>(
                "String() string",
                __Binary_ptr_String as fn(&gort::Val) -> GoString,
            ),
        ]
    }
}
fn __Binary_ptr_Eval(r: &gort::Val, a0: Map<GoString, f64>) -> f64 {
    Binary::Eval(*r.downcast_ref::<Ptr<Binary>>().unwrap(), a0)
}
fn __Binary_ptr_String(r: &gort::Val) -> GoString {
    Binary::String_(*r.downcast_ref::<Ptr<Binary>>().unwrap())
}

go_struct!(Parser { tokens, pos });
impl GoType for Parser {
    fn go_type() -> &'static gort::Type {
        gort::describe::<Self>(
            "main.Parser",
            "main",
            gort::Kind::Struct,
            32,
            || vec![],
            gort::Parts::Struct(|| {
                vec![
                    gort::Field::new::<Slice<Token>>(
                        "tokens",
                        std::mem::offset_of!(Self, tokens),
                        false,
                        false,
                        "",
                    ),
                    gort::Field::new::<isize>(
                        "pos",
                        std::mem::offset_of!(Self, pos),
                        false,
                        false,
                        "",
                    ),
                ]
            }),
        )
    }
    fn ptr_methods() -> Vec<gort::Method> {
        vec![
            gort::Method::of::<Ptr<Self>, _>(
                "main.expression(int) (main.Node, error)",
                __Parser_ptr_expression as fn(&gort::Val, isize) -> (Node, error),
            ),
            gort::Method::of::<Ptr<Self>, _>(
                "main.next() main.Token",
                __Parser_ptr_next as fn(&gort::Val) -> Token,
            ),
            gort::Method::of::<Ptr<Self>, _>(
                "main.operand() (main.Node, error)",
                __Parser_ptr_operand as fn(&gort::Val) -> (Node, error),
            ),
        ]
    }
}
fn __Parser_ptr_expression(r: &gort::Val, a0: isize) -> (Node, error) {
    Parser::expression(*r.downcast_ref::<Ptr<Parser>>().unwrap(), a0)
}
fn __Parser_ptr_next(r: &gort::Val) -> Token {
    Parser::next(*r.downcast_ref::<Ptr<Parser>>().unwrap())
}
fn __Parser_ptr_operand(r: &gort::Val) -> (Node, error) {
    Parser::operand(*r.downcast_ref::<Ptr<Parser>>().unwrap())
}
