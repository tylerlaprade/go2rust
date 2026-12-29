// Translated from Go by go2rust.

use super::*;
use go_fmt as fmt;
use go_math as math;
use go_sort as sort;
use gort::{prelude::*, Slice};

#[repr(transparent)]
pub struct Shape(pub NonEmpty);
impl Shape {
    /// Area is in square units.
    pub fn Area(this_: &NonEmpty) -> f64 {
        let f_ = this_.method::<fn(gort::Receiver) -> f64>(0);
        f_(this_.receiver())
    }
    // the length of the outline
    pub fn Perimeter(this_: &NonEmpty) -> f64 {
        let f_ = this_.method::<fn(gort::Receiver) -> f64>(1);
        f_(this_.receiver())
    }
}

/// Named is a shape that can describe itself.
#[repr(transparent)]
pub struct Named(pub NonEmpty);
impl Named {
    pub fn Area(this_: &NonEmpty) -> f64 {
        let f_ = this_.method::<fn(gort::Receiver) -> f64>(0);
        f_(this_.receiver())
    }
    pub fn Perimeter(this_: &NonEmpty) -> f64 {
        let f_ = this_.method::<fn(gort::Receiver) -> f64>(1);
        f_(this_.receiver())
    }
    pub fn String(this_: &NonEmpty) -> GoString {
        let f_ = this_.method::<fn(gort::Receiver) -> GoString>(2);
        f_(this_.receiver())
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
    pub fn Area(self) -> f64 {
        math::Pi * self.Radius * self.Radius
    }

    pub fn Perimeter(self) -> f64 {
        6.283185307179586 * self.Radius
    }

    pub fn String(self) -> GoString {
        fmt::Sprintf("circle of radius %g".into(), args![self.Radius])
    }
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Rectangle {
    pub Min: Point,
    pub Max: Point,
}

impl Rectangle {
    pub fn Width(self) -> f64 {
        self.Max.X - self.Min.X
    }

    pub fn Height(self) -> f64 {
        self.Max.Y - self.Min.Y
    }

    pub fn Area(self) -> f64 {
        Rectangle::Width(self) * Rectangle::Height(self)
    }

    pub fn Perimeter(self) -> f64 {
        2.0 * (Rectangle::Width(self) + Rectangle::Height(self))
    }
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Square {
    pub Rectangle: Rectangle,
    pub Label: GoString,
}

pub fn NewSquare(label: GoString, side: f64) -> Ptr<Square> {
    Ptr::new(Square {
        Rectangle: Rectangle {
            Max: Point { X: side, Y: side },
            ..Zero::zero()
        },
        Label: label,
    })
}

impl Square {
    pub fn String(s: Ptr<Square>) -> GoString {
        "square " + get!(s.Label)
    }

    pub fn Scale(s: Ptr<Square>, factor: f64) {
        set!(s.Rectangle.Max.X *= factor);
        set!(s.Rectangle.Max.Y *= factor);
    }
}

pub fn describe(shape: Shape) -> GoString {
    if shape == nil() {
        let s = shape;
        "nothing".into()
    } else if let (s, true) = shape.assert_ok::<Circle>() {
        fmt::Sprintf("round, center %v".into(), args![s.Center])
    } else if let (s, true) = shape.assert_ok::<Ptr<Square>>() {
        fmt::Sprintf(
            "%s, side %.1f".into(),
            args![s, Rectangle::Width(get!(s.Rectangle))],
        )
    } else if let (s, true) = shape.assert_ok::<Named>() {
        "named " + Named::String(&s)
    } else {
        let s = shape;
        fmt::Sprintf("%T".into(), variadic![s.to_any()])
    }
}

pub fn largest(Variadic(shapes): Variadic<Shape>) -> (Shape, f64) {
    let mut best: Shape = nil();
    let mut area: f64 = 0.0;
    for (_, s) in shapes.range() {
        {
            let a = Shape::Area(&s);
            if a > area {
                (best, area) = (s, a);
            }
        }
    }
    (best, area)
}

pub fn main_go() {
    let square = NewSquare("B".into(), 2.0);
    let shapes: Slice<Shape> = Slice::from(vec![
        Shape::of(Circle {
            Center: Point { X: 1.0, Y: 1.0 },
            Radius: 1.5,
        }),
        Shape::of(square),
        Shape::of(Rectangle {
            Max: Point { X: 4.0, Y: 0.5 },
            ..Zero::zero()
        }),
    ]);
    Square::Scale(square, 1.5);
    sort::Slice(
        Iface::new(shapes),
        gort::func!(move |i: isize, j: isize| -> bool {
            Shape::Area(&get!(shapes[i])) < Shape::Area(&get!(shapes[j]))
        }),
    );
    for (_, s) in shapes.range() {
        fmt::Printf(
            "%6.2f %6.2f  %s\n".into(),
            args![Shape::Area(&s), Shape::Perimeter(&s), describe(s)],
        );
    }
    let (best, area) = largest(Variadic(shapes));
    fmt::Printf(
        "largest: %v (%.2f)\n".into(),
        variadic![best.to_any(), Iface::new(area)],
    );
    {
        let (_, ok) = best.assert_ok::<fmt::Stringer>();
        if ok {
            fmt::Println(args!["the largest has a name"]);
        }
    }
    fmt::Println(args![describe(nil())]);
}
