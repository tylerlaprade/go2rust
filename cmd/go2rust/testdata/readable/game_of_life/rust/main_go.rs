// Translated from Go by go2rust.

//! Command game_of_life prints a few generations of a small grid.

use super::*;
use go_fmt as fmt;
use go_strings as strings;
use gort::{prelude::*, Map};

// The grid is small enough to read in a terminal.
pub const width: isize = 8;
pub const height: isize = 6; // rows, from the top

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
pub static conway: Global<Rule> = Global::new();
pub(crate) fn init_conway_() {
    conway.store(Rule {
        Born: 1 << 3,
        Survives: 1 << 2 | 1 << 3,
    });
}

impl Rule {
    pub fn Next(self, alive: Cell, neighbors: isize) -> Cell {
        let mut mask = self.Born;
        if alive.0 {
            mask = self.Survives;
        }
        Cell(mask & (go_shl(1u16, neighbors)) != 0)
    }
}

pub fn Parse(Variadic(rows): Variadic<GoString>) -> Grid {
    let mut g = Grid::zero();
    for (y, row) in rows.range() {
        for (x, _) in row.runes() {
            g.0[go_index(y, 6)][go_index(x, 8)] = Cell(get!(row[x]) == b'#');
        }
    }
    g
}

pub trait GridMethods {
    fn Neighbors(self, x: isize, y: isize) -> isize;
    fn Step(self, rule: Rule) -> Grid;
    fn FirstAlive(self) -> (isize, isize, bool);
}

impl GridMethods for Ptr<Grid> {
    /// Neighbors counts the live cells around x, y. The grid wraps at its edges.
    fn Neighbors(self, x: isize, y: isize) -> isize {
        let mut count: isize = 0;
        {
            let mut dy: isize = -1;
            while dy <= 1 {
                {
                    let mut dx: isize = -1;
                    while dx <= 1 {
                        if dx == 0 && dy == 0 {
                            dx += 1;
                            continue; // the cell itself
                        }
                        if get!(self.0[(y + dy + height) % height][(x + dx + width) % width]).0 {
                            count += 1;
                        }
                        dx += 1;
                    }
                }
                dy += 1;
            }
        }
        count
    }

    fn Step(self, rule: Rule) -> Grid {
        let mut next = Grid::zero();
        for y in 0..6isize {
            for x in 0..8isize {
                let neighbors1 = self.Neighbors(x, y);
                next.0[go_index(y, 6)][go_index(x, 8)] = rule.Next(get!(self.0[y][x]), neighbors1);
            }
        }
        next
    }

    fn FirstAlive(self) -> (isize, isize, bool) {
        let mut x: isize = 0;
        let mut y: isize = 0;
        let mut ok = false;
        y = 0;
        'search: while y < height {
            x = 0;
            while x < width {
                if get!(self.0[y][x]).0 {
                    ok = true;
                    break 'search;
                }
                x += 1;
            }
            y += 1;
        }
        (x, y, ok)
    }
}

impl Grid {
    pub fn String(self) -> GoString {
        let b: Ptr<strings::Builder> = Ptr::new_zero();
        for (k1, v2) in self.0.into_iter().enumerate() {
            let row = v2;
            for (k3, v4) in row.into_iter().enumerate() {
                let cell = v4;
                if cell.0 {
                    b.WriteByte(b'#');
                } else {
                    b.WriteByte(b'.');
                }
            }
            b.WriteByte(b'\n');
        }
        b.String()
    }
}

pub fn period(start: Grid, limit: isize) -> (isize, isize) {
    let first: isize = 0;
    let length: isize = 0;
    let seen: Map<Grid, isize> = Map::<Grid, isize>::new();
    {
        let (mut turn, v1): (isize, Grid) = (0, start);
        let grid = Ptr::new(v1);
        let mut grid = grid;
        while turn < limit {
            {
                let (earlier, ok) = seen.get_ok(&grid.load());
                if ok {
                    return (earlier, turn - earlier);
                }
            }
            set!(seen[grid.load()] = turn);
            grid.store(grid.Step(conway.load()));
            grid = Ptr::new(grid.load());
            turn += 1;
        }
    }
    (-1, 0)
}

pub fn main_go() {
    let glider = Parse(variadic![".#".into(), "..#".into(), "###".into()]);
    let grid = Ptr::new(glider);
    {
        let mut turn: isize = 0;
        while turn < 3 {
            fmt::Printf("turn %d\n%v".into(), args![turn, grid.load()]);
            grid.store(grid.Step(conway.load()));
            turn += 1;
        }
    }
    fmt::Println(args![grid.load() == glider]);
    let (r1, r2, r3) = grid.FirstAlive();
    fmt::Println(args![r1, r2, r3]);
    let (r4, r5) = period(glider, 200);
    fmt::Println(args![r4, r5]);
    let (r6, r7) = period(Parse(variadic!["....".into(), ".###".into()]), 10);
    fmt::Println(args![r6, r7]);
}
