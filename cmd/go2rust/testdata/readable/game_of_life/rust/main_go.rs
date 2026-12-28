// Translated from Go by go2rust.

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
        return Cell((mask & (go_shl(1u16, neighbors))) != 0u16);
    }
}

pub fn Parse(Variadic(mut rows): Variadic<GoString>) -> Grid {
    let mut g: Grid = <Grid as Zero>::zero();
    for (mut y, mut row) in rows.range() {
        for (mut x, _) in row.runes() {
            g.0[go_index(y, 6)][go_index(x, 8)] = Cell(get!(row[x]) == b'#');
        }
    }
    return g;
}

impl Grid {
    /// Neighbors counts the live cells around x, y. The grid wraps at its edges.
    pub fn Neighbors(mut g: Ptr<Grid>, mut x: isize, mut y: isize) -> isize {
        let mut count: isize = 0isize;
        {
            let mut dy: isize = -1isize;
            while dy <= 1isize {
                {
                    let mut dx: isize = -1isize;
                    while dx <= 1isize {
                        'body_1: {
                            if (dx == 0isize) && (dy == 0isize) {
                                break 'body_1; // the cell itself
                            }
                            if get!(
                                g.0[go_rem(((y + dy) + height), height)]
                                    [go_rem(((x + dx) + width), width)]
                            )
                            .0
                            {
                                count += 1isize;
                            }
                        }
                        dx += 1isize;
                    }
                }
                dy += 1isize;
            }
        }
        return count;
    }
}

impl Grid {
    pub fn Step(mut g: Ptr<Grid>, mut rule: Rule) -> Grid {
        let mut next: Grid = <Grid as Zero>::zero();
        for mut y in 0..6isize {
            for mut x in 0..8isize {
                let mut neighbors1: isize = Grid::Neighbors(g, x, y);
                next.0[go_index(y, 6)][go_index(x, 8)] =
                    Rule::Next(rule, get!(g.0[y][x]), neighbors1);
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
                    strings::Builder::WriteByte(b, b'#');
                } else {
                    strings::Builder::WriteByte(b, b'.');
                }
            }
            strings::Builder::WriteByte(b, b'\n');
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
                        if get!(g.0[y][x]).0 {
                            ok = true;
                            break 'search;
                        }
                        x += 1isize;
                    }
                }
                y += 1isize;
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
        let (mut turn, v1): (isize, _) = (0isize, start);
        let grid: Ptr<Grid> = Ptr::new(v1);
        let mut grid = grid;
        while turn < limit {
            {
                let (mut earlier, mut ok): (isize, bool) = seen.get_ok(&grid.load());
                if ok {
                    return (earlier, turn - earlier);
                }
            }
            set!(seen[grid.load()] = turn);
            grid.store(Grid::Step(grid, conway().load()));
            grid = Ptr::new(grid.load());
            turn += 1isize;
        }
    }
    return (-1isize, 0isize);
}

pub fn main_go() {
    let mut glider: Grid = Parse(variadic![
        GoString::lit(".#"),
        GoString::lit("..#"),
        GoString::lit("###")
    ]);
    let grid: Ptr<Grid> = Ptr::new(glider);
    {
        let mut turn: isize = 0isize;
        while turn < 3isize {
            fmt::Printf(GoString::lit("turn %d\n%v"), args![turn, grid.load()]);
            grid.store(Grid::Step(grid, conway().load()));
            turn += 1isize;
        }
    }
    fmt::Println(args![(grid.load() == glider)]);
    {
        let (r1, r2, r3) = Grid::FirstAlive(grid);
        fmt::Println(args![r1, r2, r3])
    };
    {
        let (r4, r5) = period(glider, 200isize);
        fmt::Println(args![r4, r5])
    };
    {
        let (r6, r7) = period(
            Parse(variadic![GoString::lit("...."), GoString::lit(".###")]),
            10isize,
        );
        fmt::Println(args![r6, r7])
    };
}
