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

//! Command game_of_life prints a few generations of a small grid.

use super::*;
use go_fmt as fmt;
use go_strings as strings;
use gort::prelude::*;

// The grid is small enough to read in a terminal.
pub const width: isize = 8isize;
pub const height: isize = 6isize; // rows, from the top
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Cell(pub bool);

#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Grid(pub [[Cell; 8]; 6]);

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Rule {
    pub Born: u16,
    pub Survives: u16,
}

/// conway is the usual rule: born with 3 neighbors, survives with 2 or 3.
pub fn conway() -> Ptr<Rule> {
    static V: std::sync::OnceLock<Ptr<Rule>> = std::sync::OnceLock::new();
    *V.get_or_init(|| Ptr::<Rule>::new_zero())
}
pub(crate) fn init_conway() {
    conway().store(Rule {
        Born: 8u16,
        Survives: 12u16,
    });
}

impl Rule {
    pub fn Next(mut self, mut alive: Cell, mut neighbors: isize) -> Cell {
        let mut mask: u16 = self.Born;
        if alive.0 {
            mask = self.Survives;
        }
        return Cell(((mask & (go_shl(1u16, neighbors))) != 0u16));
    }
}

pub fn Parse(Variadic(mut rows): Variadic<GoString>) -> Grid {
    let mut g: Grid = <Grid as Zero>::zero();
    for (k1, v2) in rows.range() {
        let mut y: isize = k1;
        let mut row: GoString = v2;
        for (k3, v4) in row.runes() {
            let mut x: isize = k3;
            {
                let i5 = y;
                let i6 = x;
                let value = Cell((row.byte_at(x) == 35u8));
                g.0[go_index(i5, 6)][go_index(i6, 8)] = value;
            }
        }
    }
    return g;
}

impl Grid {
    /// Neighbors counts the live cells around x, y. The grid wraps at its edges.
    pub fn Neighbors(mut g: Ptr<Grid>, mut x: isize, mut y: isize) -> isize {
        let mut count: isize = 0isize;
        {
            let mut dy: isize = (-1isize);
            while dy <= 1isize {
                {
                    let mut dx: isize = (-1isize);
                    while dx <= 1isize {
                        'body_1: {
                            if (dx == 0isize) && (dy == 0isize) {
                                break 'body_1; // the cell itself
                            }
                            if {
                                let t1 = go_rem(((y + dy) + height), height);
                                let i2 = t1;
                                let t3 = go_rem(((x + dx) + width), width);
                                let i4 = t3;
                                g.with(|v_| v_.0[go_index(i2, 6)][go_index(i4, 8)])
                            }
                            .0
                            {
                                count = (count + 1isize);
                            }
                        }
                        dx = (dx + 1isize);
                    }
                }
                dy = (dy + 1isize);
            }
        }
        return count;
    }
}

impl Grid {
    pub fn Step(mut g: Ptr<Grid>, mut rule: Rule) -> Grid {
        let mut next: Grid = <Grid as Zero>::zero();
        {
            let p10 = g;
            for k1 in 0..6isize {
                let mut y: isize = k1;
                for (k3, v4) in {
                    let i9 = y;
                    g.with(|v_| v_.0[go_index(i9, 6)])
                }
                .into_iter()
                .enumerate()
                {
                    let mut x: isize = (k3 as isize);
                    let mut neighbors1: isize = Grid::Neighbors(g, x, y);
                    {
                        let i5 = y;
                        let i6 = x;
                        let value = Rule::Next(
                            rule,
                            {
                                let i7 = y;
                                let i8 = x;
                                g.with(|v_| v_.0[go_index(i7, 6)][go_index(i8, 8)])
                            },
                            neighbors1,
                        );
                        next.0[go_index(i5, 6)][go_index(i6, 8)] = value;
                    }
                }
            }
        }
        return next;
    }
}

impl Grid {
    pub fn String_(mut self) -> GoString {
        let b: Ptr<strings::Builder> = Ptr::new_zero();
        for (k1, v2) in self.0.into_iter().enumerate() {
            let mut row: [Cell; 8] = v2;
            for (k3, v4) in row.into_iter().enumerate() {
                let mut cell: Cell = v4;
                if cell.0 {
                    strings::Builder::WriteByte(b, 35u8);
                } else {
                    strings::Builder::WriteByte(b, 46u8);
                }
            }
            strings::Builder::WriteByte(b, 10u8);
        }
        return strings::Builder::String_(b);
    }
}

impl Grid {
    pub fn FirstAlive(mut g: Ptr<Grid>) -> (isize, isize, bool) {
        let mut x: isize = 0isize;
        let mut y: isize = 0isize;
        let mut ok: bool = false;
        {
            y = 0isize;
            'search: while y < height {
                {
                    x = 0isize;
                    while x < width {
                        if {
                            let i1 = y;
                            let i2 = x;
                            g.with(|v_| v_.0[go_index(i1, 6)][go_index(i2, 8)])
                        }
                        .0
                        {
                            ok = true;
                            break 'search;
                        }
                        x = (x + 1isize);
                    }
                }
                y = (y + 1isize);
            }
        }
        return (x, y, ok);
    }
}

pub fn period(mut start: Grid, mut limit: isize) -> (isize, isize) {
    let mut first: isize = 0isize;
    let mut length: isize = 0isize;
    let mut seen: Map<Grid, isize> = Map::<Grid, isize>::new();
    {
        let v1 = 0isize;
        let v2 = start;
        let mut turn: isize = v1;
        let grid: Ptr<Grid> = Ptr::new(v2);
        let mut grid = grid;
        while turn < limit {
            {
                let (mut earlier, mut ok): (isize, bool) = seen.get_ok(&grid.load());
                if ok {
                    return (earlier, (turn - earlier));
                }
            }
            {
                let k3 = grid.load();
                seen.insert(k3, turn)
            };
            grid.store(Grid::Step(grid, conway().load()));
            grid = Ptr::new(grid.load());
            turn = (turn + 1isize);
        }
    }
    return ((-1isize), 0isize);
}

pub fn main_go() {
    let mut glider: Grid = Parse(Variadic(Slice::from(vec![
        GoString::lit(".#"),
        GoString::lit("..#"),
        GoString::lit("###"),
    ])));
    let grid: Ptr<Grid> = Ptr::new(glider);
    {
        let mut turn: isize = 0isize;
        while turn < 3isize {
            fmt::Printf(
                GoString::lit("turn %d\n%v"),
                Variadic(Slice::from(vec![Iface::new(turn), Iface::new(grid.load())])),
            );
            grid.store(Grid::Step(grid, conway().load()));
            turn = (turn + 1isize);
        }
    }
    fmt::Println(Variadic(Slice::from(vec![Iface::new(
        (grid.load() == glider),
    )])));
    {
        let (r1, r2, r3) = Grid::FirstAlive(grid);
        fmt::Println(Variadic(Slice::from(vec![
            Iface::new(r1),
            Iface::new(r2),
            Iface::new(r3),
        ])))
    };
    {
        let (r4, r5) = period(glider, 200isize);
        fmt::Println(Variadic(Slice::from(vec![Iface::new(r4), Iface::new(r5)])))
    };
    {
        let (r6, r7) = period(
            Parse(Variadic(Slice::from(vec![
                GoString::lit("...."),
                GoString::lit(".###"),
            ]))),
            10isize,
        );
        fmt::Println(Variadic(Slice::from(vec![Iface::new(r6), Iface::new(r7)])))
    };
}

go_newtype!(Cell, bool, compare);
impl GoType for Cell {
    fn go_type() -> &'static gort::Type {
        gort::describe_comparable::<Self>(
            "main.Cell",
            "main",
            gort::Kind::Bool,
            1,
            || vec![],
            gort::Parts::None,
        )
    }
    fn ptr_methods() -> Vec<gort::Method> {
        vec![]
    }
}

go_newtype!(Grid, [[Cell; 8]; 6], compare, seq);
impl GoType for Grid {
    fn go_type() -> &'static gort::Type {
        gort::describe_comparable::<Self>(
            "main.Grid",
            "main",
            gort::Kind::Array,
            48,
            || {
                vec![gort::Method::of::<Self, _>(
                    "String() string",
                    __Grid_String as fn(&gort::Val) -> GoString,
                )]
            },
            gort::Parts::array::<[Cell; 8], 6>(),
        )
    }
    fn ptr_methods() -> Vec<gort::Method> {
        vec![
            gort::Method::of::<Ptr<Self>, _>(
                "FirstAlive() (int, int, bool)",
                __Grid_ptr_FirstAlive as fn(&gort::Val) -> (isize, isize, bool),
            ),
            gort::Method::of::<Ptr<Self>, _>(
                "Neighbors(int, int) int",
                __Grid_ptr_Neighbors as fn(&gort::Val, isize, isize) -> isize,
            ),
            gort::Method::of::<Ptr<Self>, _>(
                "Step(main.Rule) main.Grid",
                __Grid_ptr_Step as fn(&gort::Val, Rule) -> Grid,
            ),
            gort::Method::of::<Ptr<Self>, _>(
                "String() string",
                __Grid_ptr_String as fn(&gort::Val) -> GoString,
            ),
        ]
    }
}
fn __Grid_String(r: &gort::Val) -> GoString {
    Grid::String_(*r.downcast_ref::<Grid>().unwrap())
}
fn __Grid_ptr_FirstAlive(r: &gort::Val) -> (isize, isize, bool) {
    Grid::FirstAlive(*r.downcast_ref::<Ptr<Grid>>().unwrap())
}
fn __Grid_ptr_Neighbors(r: &gort::Val, a0: isize, a1: isize) -> isize {
    Grid::Neighbors(*r.downcast_ref::<Ptr<Grid>>().unwrap(), a0, a1)
}
fn __Grid_ptr_Step(r: &gort::Val, a0: Rule) -> Grid {
    Grid::Step(*r.downcast_ref::<Ptr<Grid>>().unwrap(), a0)
}
fn __Grid_ptr_String(r: &gort::Val) -> GoString {
    Grid::String_(
        (*r.downcast_ref::<Ptr<Grid>>().unwrap()).load_receiver("main.Grid.String", "Grid"),
    )
}

go_struct!(Rule { Born, Survives } compare { Born: u16, Survives: u16 });
impl GoType for Rule {
    fn go_type() -> &'static gort::Type {
        gort::describe_comparable::<Self>(
            "main.Rule",
            "main",
            gort::Kind::Struct,
            4,
            || {
                vec![gort::Method::of::<Self, _>(
                    "Next(main.Cell, int) main.Cell",
                    __Rule_Next as fn(&gort::Val, Cell, isize) -> Cell,
                )]
            },
            gort::Parts::Struct(|| {
                vec![
                    gort::Field::new::<u16>(
                        "Born",
                        std::mem::offset_of!(Self, Born),
                        true,
                        false,
                        "",
                    ),
                    gort::Field::new::<u16>(
                        "Survives",
                        std::mem::offset_of!(Self, Survives),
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
            "Next(main.Cell, int) main.Cell",
            __Rule_ptr_Next as fn(&gort::Val, Cell, isize) -> Cell,
        )]
    }
}
fn __Rule_Next(r: &gort::Val, a0: Cell, a1: isize) -> Cell {
    Rule::Next(*r.downcast_ref::<Rule>().unwrap(), a0, a1)
}
fn __Rule_ptr_Next(r: &gort::Val, a0: Cell, a1: isize) -> Cell {
    Rule::Next(
        (*r.downcast_ref::<Ptr<Rule>>().unwrap()).load_receiver("main.Rule.Next", "Rule"),
        a0,
        a1,
    )
}
