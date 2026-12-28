// Translated from Go by go2rust.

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
    pub fn Area(mut self) -> f64 {
        return (math::Pi * self.Radius) * self.Radius;
    }
}

impl Circle {
    pub fn Perimeter(mut self) -> f64 {
        return 6.283185307179586f64 * self.Radius;
    }
}

impl Circle {
    pub fn String(mut self) -> GoString {
        return fmt::Sprintf(GoString::lit("circle of radius %g"), args![self.Radius]);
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
        return self.Max.X - self.Min.X;
    }
}

impl Rectangle {
    pub fn Height(mut self) -> f64 {
        return self.Max.Y - self.Min.Y;
    }
}

impl Rectangle {
    pub fn Area(mut self) -> f64 {
        return Rectangle::Width(self) * Rectangle::Height(self);
    }
}

impl Rectangle {
    pub fn Perimeter(mut self) -> f64 {
        return 2.0f64 * (Rectangle::Width(self) + Rectangle::Height(self));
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
        return GoString::lit("square ") + get!(s.Label);
    }
}

impl Square {
    pub fn Scale(mut s: Ptr<Square>, mut factor: f64) {
        set!(s.Rectangle.Max.X *= factor);
        set!(s.Rectangle.Max.Y *= factor);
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
            return fmt::Sprintf(GoString::lit("round, center %v"), args![s.Center]);
        } else if x1.is::<Ptr<Square>>() {
            let mut s: Ptr<Square> = x1.assert::<Ptr<Square>>();
            return fmt::Sprintf(
                GoString::lit("%s, side %.1f"),
                args![s, Rectangle::Width(get!(s.Rectangle))],
            );
        } else if x1.implements(<Named as GoType>::go_type()) {
            let mut s: Named = x1.to_any().to::<Named>();
            return GoString::lit("named ") + Named::String(&s);
        } else {
            let mut s: Shape = x1;
            return fmt::Sprintf(GoString::lit("%T"), variadic![s.to_any()]);
        }
    }
    unreachable!("go2rust: missing return")
}

pub fn largest(Variadic(mut shapes): Variadic<Shape>) -> (Shape, f64) {
    let mut best: Shape = <Shape as Zero>::zero();
    let mut area: f64 = 0.0f64;
    for (_, mut s) in shapes.range() {
        {
            let mut a: f64 = Shape::Area(&s);
            if a > area {
                (best, area) = (s, a);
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
        gort::func!(move |mut i: isize, mut j: isize| -> bool {
            return Shape::Area(&get!(shapes[i])) < Shape::Area(&get!(shapes[j]));
        }),
    );
    for (_, mut s) in shapes.range() {
        fmt::Printf(
            GoString::lit("%6.2f %6.2f  %s\n"),
            args![Shape::Area(&s), Shape::Perimeter(&s), describe(s)],
        );
    }
    let (mut best, mut area): (Shape, f64) = largest(Variadic(shapes));
    fmt::Printf(
        GoString::lit("largest: %v (%.2f)\n"),
        variadic![best.to_any(), Iface::new(area)],
    );
    {
        let (_, mut ok): (_, bool) = {
            let (r, ok3) = best.assert_iface_ok(<fmt::Stringer as GoType>::go_type());
            (r.to::<fmt::Stringer>(), ok3)
        };
        if ok {
            fmt::Println(args![GoString::lit("the largest has a name")]);
        }
    }
    fmt::Println(args![describe(<Shape as Zero>::zero())]);
}
