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
use go_math as math;
use go_sort as sort;
use gort::prelude::*;

#[repr(transparent)]
pub struct Shape(pub NonEmpty);
impl Shape {
    /// Area is in square units.
    pub fn Area(this_: &NonEmpty) -> f64 {
        let f_ = this_.method::<fn(&gort::Val) -> f64>(0);
        f_(this_.val())
    }
    // the length of the outline
    pub fn Perimeter(this_: &NonEmpty) -> f64 {
        let f_ = this_.method::<fn(&gort::Val) -> f64>(1);
        f_(this_.val())
    }
}

/// Named is a shape that can describe itself.
#[repr(transparent)]
pub struct Named(pub NonEmpty);
impl Named {
    pub fn Area(this_: &NonEmpty) -> f64 {
        let f_ = this_.method::<fn(&gort::Val) -> f64>(0);
        f_(this_.val())
    }
    pub fn Perimeter(this_: &NonEmpty) -> f64 {
        let f_ = this_.method::<fn(&gort::Val) -> f64>(1);
        f_(this_.val())
    }
    pub fn String(this_: &NonEmpty) -> GoString {
        let f_ = this_.method::<fn(&gort::Val) -> GoString>(2);
        f_(this_.val())
    }
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Point {
    pub X: f64,
    pub Y: f64,
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Circle {
    pub Center: Point,
    pub Radius: f64,
}

impl Circle {
    pub fn Area(mut self) -> f64 {
        return ((math::Pi * self.Radius) * self.Radius);
    }
}

impl Circle {
    pub fn Perimeter(mut self) -> f64 {
        return (6.283185307179586f64 * self.Radius);
    }
}

impl Circle {
    pub fn String(mut self) -> GoString {
        return fmt::Sprintf(
            GoString::lit("circle of radius %g"),
            Variadic(gort::Slice::from(vec![Iface::new(self.Radius)])),
        );
    }
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Rectangle {
    pub Min: Point,
    pub Max: Point,
}

impl Rectangle {
    pub fn Width(mut self) -> f64 {
        return (self.Max.X - self.Min.X);
    }
}

impl Rectangle {
    pub fn Height(mut self) -> f64 {
        return (self.Max.Y - self.Min.Y);
    }
}

impl Rectangle {
    pub fn Area(mut self) -> f64 {
        return (Rectangle::Width(self) * Rectangle::Height(self));
    }
}

impl Rectangle {
    pub fn Perimeter(mut self) -> f64 {
        return (2.0f64 * (Rectangle::Width(self) + Rectangle::Height(self)));
    }
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Square {
    pub Rectangle: Rectangle,
    pub Label: GoString,
}

pub fn NewSquare(mut label: GoString, mut side: f64) -> Ptr<Square> {
    return Ptr::new(Square {
        Rectangle: Rectangle {
            Max: Point { X: side, Y: side },
            ..Zero::zero()
        },
        Label: label,
    });
}

impl Square {
    pub fn String(mut s: Ptr<Square>) -> GoString {
        return (GoString::lit("square ") + s.with(|v_| v_.Label));
    }
}

impl Square {
    pub fn Scale(mut s: Ptr<Square>, mut factor: f64) {
        {
            let value = (s.with(|v_| v_.Rectangle.Max.X) * factor);
            s.with_mut(|v_| v_.Rectangle.Max.X = value);
        }
        {
            let value = (s.with(|v_| v_.Rectangle.Max.Y) * factor);
            s.with_mut(|v_| v_.Rectangle.Max.Y = value);
        }
    }
}

pub fn describe(mut shape: Shape) -> GoString {
    {
        let x1 = shape;
        if x1.is_nil() {
            let mut s: Shape = x1;
            return GoString::lit("nothing");
        } else if x1.is::<Circle>() {
            let mut s: Circle = x1.assert::<Circle>();
            return fmt::Sprintf(
                GoString::lit("round, center %v"),
                Variadic(gort::Slice::from(vec![Iface::new(s.Center)])),
            );
        } else if x1.is::<Ptr<Square>>() {
            let mut s: Ptr<Square> = x1.assert::<Ptr<Square>>();
            return fmt::Sprintf(
                GoString::lit("%s, side %.1f"),
                Variadic(gort::Slice::from(vec![
                    Iface::new(s),
                    Iface::new(Rectangle::Width(s.with(|v_| v_.Rectangle))),
                ])),
            );
        } else if x1.implements(&["Area() float64", "Perimeter() float64", "String() string"]) {
            let mut s: Named = x1.to_any().to::<Named>();
            return (GoString::lit("named ") + Named::String(&s));
        } else {
            let mut s: Shape = x1;
            return fmt::Sprintf(
                GoString::lit("%T"),
                Variadic(gort::Slice::from(vec![s.to_any()])),
            );
        }
    }
    unreachable!("go2rust: missing return")
}

pub fn largest(Variadic(mut shapes): Variadic<Shape>) -> (Shape, f64) {
    let mut best: Shape = <Shape as Zero>::zero();
    let mut area: f64 = 0.0f64;
    for (k1, v2) in shapes.range() {
        let mut s: Shape = v2;
        {
            let mut a: f64 = Shape::Area(&s);
            if a > area {
                {
                    let v3 = s;
                    let v4 = a;
                    best = v3;
                    area = v4;
                }
            }
        }
    }
    return (best, area);
}

pub fn main_go() {
    let mut square: Ptr<Square> = NewSquare(GoString::lit("B"), 2.0f64);
    let mut shapes: gort::Slice<Shape> = gort::Slice::from(vec![
        Iface::new(Circle {
            Center: Point {
                X: 1.0f64,
                Y: 1.0f64,
            },
            Radius: 1.5f64,
        })
        .to::<Shape>(),
        Iface::new(square).to::<Shape>(),
        Iface::new(Rectangle {
            Max: Point {
                X: 4.0f64,
                Y: 0.5f64,
            },
            ..Zero::zero()
        })
        .to::<Shape>(),
    ]);
    Square::Scale(square, 1.5f64);
    sort::Slice(
        Iface::new(shapes),
        gort::Func::from(move |mut i: isize, mut j: isize| -> bool {
            return ({
                let t1 = shapes;
                let t2 = i;
                Shape::Area(&t1.elem_ptr(t2).load())
            } < {
                let t3 = shapes;
                let t4 = j;
                Shape::Area(&t3.elem_ptr(t4).load())
            });
        }),
    );
    for (k5, v6) in shapes.range() {
        let mut s: Shape = v6;
        {
            let a7 = Iface::new(Shape::Area(&s));
            let a8 = Iface::new(Shape::Perimeter(&s));
            let a9 = Iface::new(describe(s));
            fmt::Printf(
                GoString::lit("%6.2f %6.2f  %s\n"),
                Variadic(gort::Slice::from(vec![a7, a8, a9])),
            )
        };
    }
    let (mut best, mut area): (Shape, f64) = largest(Variadic(shapes));
    fmt::Printf(
        GoString::lit("largest: %v (%.2f)\n"),
        Variadic(gort::Slice::from(vec![best.to_any(), Iface::new(area)])),
    );
    {
        let (_, mut ok): (_, bool) = {
            let (r, ok10) = best.assert_iface_ok(&["String() string"]);
            (r.to::<fmt::Stringer>(), ok10)
        };
        if ok {
            fmt::Println(Variadic(gort::Slice::from(vec![Iface::new(
                GoString::lit("the largest has a name"),
            )])));
        }
    }
    fmt::Println(Variadic(gort::Slice::from(vec![Iface::new(describe(
        <Shape as Zero>::zero(),
    ))])));
}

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
    promoted Area() -> f64 = "Area() float64" => { |v_| Rectangle::Area(v_.Rectangle), |p_| Rectangle::Area(p_.project(|v_| &mut v_.Rectangle).load()) };
    promoted Height() -> f64 = "Height() float64" => { |v_| Rectangle::Height(v_.Rectangle), |p_| Rectangle::Height(p_.project(|v_| &mut v_.Rectangle).load()) };
    promoted Perimeter() -> f64 = "Perimeter() float64" => { |v_| Rectangle::Perimeter(v_.Rectangle), |p_| Rectangle::Perimeter(p_.project(|v_| &mut v_.Rectangle).load()) };
    pointer Scale(a0_: f64) -> () = "Scale(float64)";
    pointer String() -> GoString = "String() string";
    promoted Width() -> f64 = "Width() float64" => { |v_| Rectangle::Width(v_.Rectangle), |p_| Rectangle::Width(p_.project(|v_| &mut v_.Rectangle).load()) };
}
