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
    pub fn Area(this: &NonEmpty) -> f64 {
        let f = this.method::<fn(&gort::Val) -> f64>(0);
        f(this.val())
    }
    // the length of the outline
    pub fn Perimeter(this: &NonEmpty) -> f64 {
        let f = this.method::<fn(&gort::Val) -> f64>(1);
        f(this.val())
    }
}

/// Named is a shape that can describe itself.
#[repr(transparent)]
pub struct Named(pub NonEmpty);
impl Named {
    pub fn Area(this: &NonEmpty) -> f64 {
        let f = this.method::<fn(&gort::Val) -> f64>(0);
        f(this.val())
    }
    pub fn Perimeter(this: &NonEmpty) -> f64 {
        let f = this.method::<fn(&gort::Val) -> f64>(1);
        f(this.val())
    }
    pub fn String_(this: &NonEmpty) -> GoString {
        let f = this.method::<fn(&gort::Val) -> GoString>(2);
        f(this.val())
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
    pub fn String_(mut self) -> GoString {
        return fmt::Sprintf(
            GoString::lit("circle of radius %g"),
            Variadic(Slice::from(vec![Iface::new(self.Radius)])),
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
    pub fn String_(mut s: Ptr<Square>) -> GoString {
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
                Variadic(Slice::from(vec![Iface::new(s.Center)])),
            );
        } else if x1.is::<Ptr<Square>>() {
            let mut s: Ptr<Square> = x1.assert::<Ptr<Square>>();
            return fmt::Sprintf(
                GoString::lit("%s, side %.1f"),
                Variadic(Slice::from(vec![
                    Iface::new(s),
                    Iface::new(Rectangle::Width(s.with(|v_| v_.Rectangle))),
                ])),
            );
        } else if x1.implements(&["Area() float64", "Perimeter() float64", "String() string"]) {
            let mut s: Named = x1.to_any().to::<Named>();
            return (GoString::lit("named ") + Named::String_(&s));
        } else {
            let mut s: Shape = x1;
            return fmt::Sprintf(GoString::lit("%T"), Variadic(Slice::from(vec![s.to_any()])));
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
    let mut shapes: Slice<Shape> = Slice::from(vec![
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
    sort::Slice_(
        Iface::new(shapes),
        Func::from(move |mut i: isize, mut j: isize| -> bool {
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
                Variadic(Slice::from(vec![a7, a8, a9])),
            )
        };
    }
    let (mut best, mut area): (Shape, f64) = largest(Variadic(shapes));
    fmt::Printf(
        GoString::lit("largest: %v (%.2f)\n"),
        Variadic(Slice::from(vec![best.to_any(), Iface::new(area)])),
    );
    {
        let (_, mut ok): (_, bool) = {
            let (r, ok10) = best.assert_iface_ok(&["String() string"]);
            (r.to::<fmt::Stringer>(), ok10)
        };
        if ok {
            fmt::Println(Variadic(Slice::from(vec![Iface::new(GoString::lit(
                "the largest has a name",
            ))])));
        }
    }
    fmt::Println(Variadic(Slice::from(vec![Iface::new(describe(
        <Shape as Zero>::zero(),
    ))])));
}

go_interface!(Shape: NonEmpty);
impl GoType for Shape {
    fn go_type() -> &'static gort::Type {
        gort::describe_interface::<Self>(
            "main.Shape",
            "main",
            &["Area() float64", "Perimeter() float64"],
            || {
                vec![
                    <Func<dyn Fn() -> f64 + Send + Sync> as GoType>::go_type,
                    <Func<dyn Fn() -> f64 + Send + Sync> as GoType>::go_type,
                ]
            },
        )
    }
}

go_interface!(Named: NonEmpty);
impl GoType for Named {
    fn go_type() -> &'static gort::Type {
        gort::describe_interface::<Self>(
            "main.Named",
            "main",
            &["Area() float64", "Perimeter() float64", "String() string"],
            || {
                vec![
                    <Func<dyn Fn() -> f64 + Send + Sync> as GoType>::go_type,
                    <Func<dyn Fn() -> f64 + Send + Sync> as GoType>::go_type,
                    <Func<dyn Fn() -> GoString + Send + Sync> as GoType>::go_type,
                ]
            },
        )
    }
}

go_struct!(Point { X, Y } compare { X: f64, Y: f64 });
impl GoType for Point {
    fn go_type() -> &'static gort::Type {
        gort::describe_comparable::<Self>(
            "main.Point",
            "main",
            gort::Kind::Struct,
            16,
            || vec![],
            gort::Parts::Struct(|| {
                vec![
                    gort::Field::new::<f64>("X", std::mem::offset_of!(Self, X), true, false, ""),
                    gort::Field::new::<f64>("Y", std::mem::offset_of!(Self, Y), true, false, ""),
                ]
            }),
        )
    }
    fn ptr_methods() -> Vec<gort::Method> {
        vec![]
    }
}

go_struct!(Circle { Center, Radius } compare { Center: Point, Radius: f64 });
impl GoType for Circle {
    fn go_type() -> &'static gort::Type {
        gort::describe_comparable::<Self>(
            "main.Circle",
            "main",
            gort::Kind::Struct,
            24,
            || {
                vec![
                    gort::Method::of::<Self, _>(
                        "Area() float64",
                        __Circle_Area as fn(&gort::Val) -> f64,
                    ),
                    gort::Method::of::<Self, _>(
                        "Perimeter() float64",
                        __Circle_Perimeter as fn(&gort::Val) -> f64,
                    ),
                    gort::Method::of::<Self, _>(
                        "String() string",
                        __Circle_String as fn(&gort::Val) -> GoString,
                    ),
                ]
            },
            gort::Parts::Struct(|| {
                vec![
                    gort::Field::new::<Point>(
                        "Center",
                        std::mem::offset_of!(Self, Center),
                        true,
                        false,
                        "",
                    ),
                    gort::Field::new::<f64>(
                        "Radius",
                        std::mem::offset_of!(Self, Radius),
                        true,
                        false,
                        "",
                    ),
                ]
            }),
        )
    }
    fn ptr_methods() -> Vec<gort::Method> {
        vec![
            gort::Method::of::<Ptr<Self>, _>(
                "Area() float64",
                __Circle_ptr_Area as fn(&gort::Val) -> f64,
            ),
            gort::Method::of::<Ptr<Self>, _>(
                "Perimeter() float64",
                __Circle_ptr_Perimeter as fn(&gort::Val) -> f64,
            ),
            gort::Method::of::<Ptr<Self>, _>(
                "String() string",
                __Circle_ptr_String as fn(&gort::Val) -> GoString,
            ),
        ]
    }
}
fn __Circle_Area(r: &gort::Val) -> f64 {
    Circle::Area(*r.downcast_ref::<Circle>().unwrap())
}
fn __Circle_Perimeter(r: &gort::Val) -> f64 {
    Circle::Perimeter(*r.downcast_ref::<Circle>().unwrap())
}
fn __Circle_String(r: &gort::Val) -> GoString {
    Circle::String_(*r.downcast_ref::<Circle>().unwrap())
}
fn __Circle_ptr_Area(r: &gort::Val) -> f64 {
    Circle::Area(
        (*r.downcast_ref::<Ptr<Circle>>().unwrap()).load_receiver("main.Circle.Area", "Circle"),
    )
}
fn __Circle_ptr_Perimeter(r: &gort::Val) -> f64 {
    Circle::Perimeter(
        (*r.downcast_ref::<Ptr<Circle>>().unwrap())
            .load_receiver("main.Circle.Perimeter", "Circle"),
    )
}
fn __Circle_ptr_String(r: &gort::Val) -> GoString {
    Circle::String_(
        (*r.downcast_ref::<Ptr<Circle>>().unwrap()).load_receiver("main.Circle.String", "Circle"),
    )
}

go_struct!(Rectangle { Min, Max } compare { Min: Point, Max: Point });
impl GoType for Rectangle {
    fn go_type() -> &'static gort::Type {
        gort::describe_comparable::<Self>(
            "main.Rectangle",
            "main",
            gort::Kind::Struct,
            32,
            || {
                vec![
                    gort::Method::of::<Self, _>(
                        "Area() float64",
                        __Rectangle_Area as fn(&gort::Val) -> f64,
                    ),
                    gort::Method::of::<Self, _>(
                        "Height() float64",
                        __Rectangle_Height as fn(&gort::Val) -> f64,
                    ),
                    gort::Method::of::<Self, _>(
                        "Perimeter() float64",
                        __Rectangle_Perimeter as fn(&gort::Val) -> f64,
                    ),
                    gort::Method::of::<Self, _>(
                        "Width() float64",
                        __Rectangle_Width as fn(&gort::Val) -> f64,
                    ),
                ]
            },
            gort::Parts::Struct(|| {
                vec![
                    gort::Field::new::<Point>(
                        "Min",
                        std::mem::offset_of!(Self, Min),
                        true,
                        false,
                        "",
                    ),
                    gort::Field::new::<Point>(
                        "Max",
                        std::mem::offset_of!(Self, Max),
                        true,
                        false,
                        "",
                    ),
                ]
            }),
        )
    }
    fn ptr_methods() -> Vec<gort::Method> {
        vec![
            gort::Method::of::<Ptr<Self>, _>(
                "Area() float64",
                __Rectangle_ptr_Area as fn(&gort::Val) -> f64,
            ),
            gort::Method::of::<Ptr<Self>, _>(
                "Height() float64",
                __Rectangle_ptr_Height as fn(&gort::Val) -> f64,
            ),
            gort::Method::of::<Ptr<Self>, _>(
                "Perimeter() float64",
                __Rectangle_ptr_Perimeter as fn(&gort::Val) -> f64,
            ),
            gort::Method::of::<Ptr<Self>, _>(
                "Width() float64",
                __Rectangle_ptr_Width as fn(&gort::Val) -> f64,
            ),
        ]
    }
}
fn __Rectangle_Area(r: &gort::Val) -> f64 {
    Rectangle::Area(*r.downcast_ref::<Rectangle>().unwrap())
}
fn __Rectangle_Height(r: &gort::Val) -> f64 {
    Rectangle::Height(*r.downcast_ref::<Rectangle>().unwrap())
}
fn __Rectangle_Perimeter(r: &gort::Val) -> f64 {
    Rectangle::Perimeter(*r.downcast_ref::<Rectangle>().unwrap())
}
fn __Rectangle_Width(r: &gort::Val) -> f64 {
    Rectangle::Width(*r.downcast_ref::<Rectangle>().unwrap())
}
fn __Rectangle_ptr_Area(r: &gort::Val) -> f64 {
    Rectangle::Area(
        (*r.downcast_ref::<Ptr<Rectangle>>().unwrap())
            .load_receiver("main.Rectangle.Area", "Rectangle"),
    )
}
fn __Rectangle_ptr_Height(r: &gort::Val) -> f64 {
    Rectangle::Height(
        (*r.downcast_ref::<Ptr<Rectangle>>().unwrap())
            .load_receiver("main.Rectangle.Height", "Rectangle"),
    )
}
fn __Rectangle_ptr_Perimeter(r: &gort::Val) -> f64 {
    Rectangle::Perimeter(
        (*r.downcast_ref::<Ptr<Rectangle>>().unwrap())
            .load_receiver("main.Rectangle.Perimeter", "Rectangle"),
    )
}
fn __Rectangle_ptr_Width(r: &gort::Val) -> f64 {
    Rectangle::Width(
        (*r.downcast_ref::<Ptr<Rectangle>>().unwrap())
            .load_receiver("main.Rectangle.Width", "Rectangle"),
    )
}

go_struct!(Square { Rectangle, Label } compare { Rectangle: Rectangle, Label: GoString });
impl GoType for Square {
    fn go_type() -> &'static gort::Type {
        gort::describe_comparable::<Self>(
            "main.Square",
            "main",
            gort::Kind::Struct,
            48,
            || {
                vec![
                    gort::Method::of::<Self, _>(
                        "Area() float64",
                        __Square_Area as fn(&gort::Val) -> f64,
                    ),
                    gort::Method::of::<Self, _>(
                        "Height() float64",
                        __Square_Height as fn(&gort::Val) -> f64,
                    ),
                    gort::Method::of::<Self, _>(
                        "Perimeter() float64",
                        __Square_Perimeter as fn(&gort::Val) -> f64,
                    ),
                    gort::Method::of::<Self, _>(
                        "Width() float64",
                        __Square_Width as fn(&gort::Val) -> f64,
                    ),
                ]
            },
            gort::Parts::Struct(|| {
                vec![
                    gort::Field::new::<Rectangle>(
                        "Rectangle",
                        std::mem::offset_of!(Self, Rectangle),
                        true,
                        true,
                        "",
                    ),
                    gort::Field::new::<GoString>(
                        "Label",
                        std::mem::offset_of!(Self, Label),
                        true,
                        false,
                        "",
                    ),
                ]
            }),
        )
    }
    fn ptr_methods() -> Vec<gort::Method> {
        vec![
            gort::Method::of::<Ptr<Self>, _>(
                "Area() float64",
                __Square_ptr_Area as fn(&gort::Val) -> f64,
            ),
            gort::Method::of::<Ptr<Self>, _>(
                "Height() float64",
                __Square_ptr_Height as fn(&gort::Val) -> f64,
            ),
            gort::Method::of::<Ptr<Self>, _>(
                "Perimeter() float64",
                __Square_ptr_Perimeter as fn(&gort::Val) -> f64,
            ),
            gort::Method::of::<Ptr<Self>, _>(
                "Scale(float64)",
                __Square_ptr_Scale as fn(&gort::Val, f64) -> (),
            ),
            gort::Method::of::<Ptr<Self>, _>(
                "String() string",
                __Square_ptr_String as fn(&gort::Val) -> GoString,
            ),
            gort::Method::of::<Ptr<Self>, _>(
                "Width() float64",
                __Square_ptr_Width as fn(&gort::Val) -> f64,
            ),
        ]
    }
}
fn __Square_Area(r: &gort::Val) -> f64 {
    Rectangle::Area((*r.downcast_ref::<Square>().unwrap()).Rectangle)
}
fn __Square_Height(r: &gort::Val) -> f64 {
    Rectangle::Height((*r.downcast_ref::<Square>().unwrap()).Rectangle)
}
fn __Square_Perimeter(r: &gort::Val) -> f64 {
    Rectangle::Perimeter((*r.downcast_ref::<Square>().unwrap()).Rectangle)
}
fn __Square_Width(r: &gort::Val) -> f64 {
    Rectangle::Width((*r.downcast_ref::<Square>().unwrap()).Rectangle)
}
fn __Square_ptr_Area(r: &gort::Val) -> f64 {
    Rectangle::Area(
        (*r.downcast_ref::<Ptr<Square>>().unwrap())
            .project(|v_| &mut v_.Rectangle)
            .load(),
    )
}
fn __Square_ptr_Height(r: &gort::Val) -> f64 {
    Rectangle::Height(
        (*r.downcast_ref::<Ptr<Square>>().unwrap())
            .project(|v_| &mut v_.Rectangle)
            .load(),
    )
}
fn __Square_ptr_Perimeter(r: &gort::Val) -> f64 {
    Rectangle::Perimeter(
        (*r.downcast_ref::<Ptr<Square>>().unwrap())
            .project(|v_| &mut v_.Rectangle)
            .load(),
    )
}
fn __Square_ptr_Scale(r: &gort::Val, a0: f64) -> () {
    Square::Scale(*r.downcast_ref::<Ptr<Square>>().unwrap(), a0)
}
fn __Square_ptr_String(r: &gort::Val) -> GoString {
    Square::String_(*r.downcast_ref::<Ptr<Square>>().unwrap())
}
fn __Square_ptr_Width(r: &gort::Val) -> f64 {
    Rectangle::Width(
        (*r.downcast_ref::<Ptr<Square>>().unwrap())
            .project(|v_| &mut v_.Rectangle)
            .load(),
    )
}
