// Translated from Go by go2rust.

use super::*;
use gort::prelude::*;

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
    GoString, compare, order, add => gort::Parts::None;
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
