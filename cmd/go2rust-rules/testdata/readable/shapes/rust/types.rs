// Translated from Go by go2rust.

use super::*;
use gort::prelude::*;

go_metadata! {
    interface Shape("main.Shape", "main", NonEmpty) {
        "Area() float64" => gort::Func<dyn Fn() -> f64 + Send + Sync>,
        "Perimeter() float64" => gort::Func<dyn Fn() -> f64 + Send + Sync>,
    }
}

go_metadata! {
    interface Named("main.Named", "main", NonEmpty) {
        "Area() float64" => gort::Func<dyn Fn() -> f64 + Send + Sync>,
        "Perimeter() float64" => gort::Func<dyn Fn() -> f64 + Send + Sync>,
        "String() string" => gort::Func<dyn Fn() -> GoString + Send + Sync>,
    }
}

go_metadata! {
    struct Point("main.Point", "main", 16, comparable) {
        exported X: f64,
        exported Y: f64,
    }
}

go_metadata! {
    struct Circle("main.Circle", "main", 24, comparable) {
        exported Center: Point,
        exported Radius: f64,
    }
    value Area() -> f64 = "Area() float64";
    value Perimeter() -> f64 = "Perimeter() float64";
    value String() -> GoString = "String() string";
}

go_metadata! {
    struct Rectangle("main.Rectangle", "main", 32, comparable) {
        exported Min: Point,
        exported Max: Point,
    }
    value Area() -> f64 = "Area() float64";
    value Height() -> f64 = "Height() float64";
    value Perimeter() -> f64 = "Perimeter() float64";
    value Width() -> f64 = "Width() float64";
}

go_metadata! {
    struct Square("main.Square", "main", 48, comparable) {
        exported [embedded] Rectangle: Rectangle,
        exported Label: GoString,
    }
    promoted Area() -> f64 = "Area() float64" => { |v_| Rectangle::Area(v_.Rectangle), |p_| Rectangle::Area(get!(p_.Rectangle)) };
    promoted Height() -> f64 = "Height() float64" => { |v_| Rectangle::Height(v_.Rectangle), |p_| Rectangle::Height(get!(p_.Rectangle)) };
    promoted Perimeter() -> f64 = "Perimeter() float64" => { |v_| Rectangle::Perimeter(v_.Rectangle), |p_| Rectangle::Perimeter(get!(p_.Rectangle)) };
    pointer Scale(a0_: f64) -> () = "Scale(float64)";
    pointer String() -> GoString = "String() string";
    promoted Width() -> f64 = "Width() float64" => { |v_| Rectangle::Width(v_.Rectangle), |p_| Rectangle::Width(get!(p_.Rectangle)) };
}
