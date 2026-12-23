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
pub(crate) fn init_conway_() {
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
    pub fn String(mut self) -> GoString {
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
        return strings::Builder::String(b);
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
    let mut seen: gort::Map<Grid, isize> = gort::Map::<Grid, isize>::new();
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
    let mut glider: Grid = Parse(Variadic(gort::Slice::from(vec![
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
                Variadic(gort::Slice::from(vec![
                    Iface::new(turn),
                    Iface::new(grid.load()),
                ])),
            );
            grid.store(Grid::Step(grid, conway().load()));
            turn = (turn + 1isize);
        }
    }
    fmt::Println(Variadic(gort::Slice::from(vec![Iface::new(
        (grid.load() == glider),
    )])));
    {
        let (r1, r2, r3) = Grid::FirstAlive(grid);
        fmt::Println(Variadic(gort::Slice::from(vec![
            Iface::new(r1),
            Iface::new(r2),
            Iface::new(r3),
        ])))
    };
    {
        let (r4, r5) = period(glider, 200isize);
        fmt::Println(Variadic(gort::Slice::from(vec![
            Iface::new(r4),
            Iface::new(r5),
        ])))
    };
    {
        let (r6, r7) = period(
            Parse(Variadic(gort::Slice::from(vec![
                GoString::lit("...."),
                GoString::lit(".###"),
            ]))),
            10isize,
        );
        fmt::Println(Variadic(gort::Slice::from(vec![
            Iface::new(r6),
            Iface::new(r7),
        ])))
    };
}

go_metadata! {
    newtype Cell("main.Cell", "main", 1, comparable, Bool)
    bool, compare => gort::Parts::None;
}

go_metadata! {
    newtype Grid("main.Grid", "main", 48, comparable, Array)
    [[Cell; 8]; 6], compare, seq => gort::Parts::array::<[Cell; 8], 6>();
    pointer FirstAlive() -> (isize, isize, bool) = "FirstAlive() (int, int, bool)";
    pointer Neighbors(a0_: isize, a1_: isize) -> isize = "Neighbors(int, int) int";
    pointer Step(a0_: Rule) -> Grid = "Step(main.Rule) main.Grid";
    value String() -> GoString = "String() string";
}

go_metadata! {
    struct Rule("main.Rule", "main", 4, comparable) {
        exported Born: u16,
        exported Survives: u16,
    }
    value Next(a0_: Cell, a1_: isize) -> Cell = "Next(main.Cell, int) main.Cell";
}
