// Translated from Go by go2rust.

use super::*;
use gort::prelude::*;

go_metadata! {
    newtype Cell("main.Cell", "main", 1, comparable, Bool)
    bool, compare => gort::Parts::None;
}

go_metadata! {
    newtype Grid("main.Grid", "main", 48, comparable, Array)
    [[Cell; 8]; 6], compare, array => gort::Parts::array::<[Cell; 8], 6>();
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
