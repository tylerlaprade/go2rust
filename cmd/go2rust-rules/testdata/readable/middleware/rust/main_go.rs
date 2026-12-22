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
use go_strings as strings;
use gort::prelude::*;

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Request {
    pub Path: GoString,
    pub User: GoString,
}

#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Handler(pub Func<dyn Fn(Request) -> (GoString, error) + Send + Sync>);

#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Middleware(pub Func<dyn Fn(Handler) -> Handler + Send + Sync>);

#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Option_(pub Func<dyn Fn(Ptr<Router>) + Send + Sync>);

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Router {
    pub routes: Map<GoString, Handler>,
    pub chain: Slice<Middleware>,
    pub prefix: GoString,
    pub onError: Func<dyn Fn(error) -> GoString + Send + Sync>,
}

pub fn WithPrefix(mut prefix: GoString) -> Option_ {
    return Option_(Func::from(move |mut r: Ptr<Router>| -> () {
        r.with_mut(|v_| v_.prefix = prefix);
    }));
}

pub fn WithMiddleware(Variadic(mut chain): Variadic<Middleware>) -> Option_ {
    return Option_(Func::from(move |mut r: Ptr<Router>| -> () {
        {
            let value = {
                let t1 = r.with(|v_| v_.chain);
                t1.append_slice(&chain)
            };
            r.with_mut(|v_| v_.chain = value)
        };
    }));
}

pub fn NewRouter(Variadic(mut options): Variadic<Option_>) -> Ptr<Router> {
    let mut r: Ptr<Router> = Ptr::new(Router {
        routes: Map::<GoString, Handler>::new(),
        onError: Func::from(move |mut err: error| -> GoString {
            return (GoString::lit("error: ") + error::Error(&err));
        }),
        ..Zero::zero()
    });
    for (k1, v2) in options.range() {
        let mut option: Option_ = v2;
        option.0.get()(r);
    }
    return r;
}

impl Router {
    pub fn Handle(mut r: Ptr<Router>, mut path: GoString, mut handler: Handler) {
        {
            let mut i: isize = ({
                let t1 = r.with(|v_| v_.chain);
                t1
            }
            .len()
                - 1isize);
            while i >= 0isize {
                handler = {
                    let t2 = r.with(|v_| v_.chain).get(i);
                    t2.0.get()(handler)
                };
                i = (i - 1isize);
            }
        }
        {
            let t3 = r.with(|v_| v_.routes);
            let k4 = (r.with(|v_| v_.prefix) + path);
            t3.insert(k4, handler)
        };
    }
}

impl Router {
    pub fn Serve(mut r: Ptr<Router>, mut req: Request) -> GoString {
        let (mut handler, mut ok): (Handler, bool) = r.with(|v_| v_.routes).get_ok(&req.Path);
        if !ok {
            return GoString::lit("not found");
        }
        let (mut body, mut err): (GoString, error) = handler.0.get()(req);
        if !err.is_nil() {
            return {
                let t1 = r.with(|v_| v_.onError);
                t1.get()(err)
            };
        }
        return body;
    }
}

pub fn counting(mut counts: Map<GoString, isize>) -> Middleware {
    return Middleware(Func::from(move |mut next: Handler| -> Handler {
        return Handler(Func::from(move |mut req: Request| -> (GoString, error) {
            {
                let value = (counts.get(&req.Path) + 1isize);
                counts.insert(req.Path, value)
            };
            return next.0.get()(req);
        }));
    }));
}

pub fn signedIn(mut next: Handler) -> Handler {
    return Handler(Func::from(move |mut req: Request| -> (GoString, error) {
        if req.User == GoString::lit("") {
            return (
                GoString::lit(""),
                fmt::Errorf(
                    GoString::lit("%s needs a user"),
                    Variadic(Slice::from(vec![Iface::new(req.Path)])),
                ),
            );
        }
        return next.0.get()(req);
    }));
}

pub fn sequence(mut start: isize) -> Func<dyn Fn() -> isize + Send + Sync> {
    let next: Ptr<isize> = Ptr::new(start);
    return Func::from(move || -> isize {
        let result0 = Ptr::<isize>::new_zero();
        defer_scope(|defers| {
            {
                defers.push(Box::new(move || {
                    gort::panic::deferred(Some(concat!(module_path!(), ":1590")));
                    {
                        let value = (next.load() + 1isize);
                        next.store(value);
                    }
                }));
            }
            {
                let r1 = next.load();
                result0.store(r1);
                return;
            }
        });
        result0.load()
    });
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Greeter {
    pub greeting: GoString,
}

impl Greeter {
    pub fn Greet(mut self, mut req: Request) -> (GoString, error) {
        return (
            ((self.greeting + GoString::lit(", ")) + req.User),
            <error as Zero>::zero(),
        );
    }
}

pub fn main_go() {
    let mut counts: Map<GoString, isize> = Map::<GoString, isize>::new();
    let mut router: Ptr<Router> = {
        let a1 = WithPrefix(GoString::lit("/api"));
        let a4 = {
            let a2 = counting(counts);
            let a3 = Middleware(Func::from(signedIn));
            WithMiddleware(Variadic(Slice::from(vec![a2, a3])))
        };
        NewRouter(Variadic(Slice::from(vec![a1, a4])))
    };
    let mut ticket: Func<dyn Fn() -> isize + Send + Sync> = sequence(100isize);
    Router::Handle(
        router,
        GoString::lit("/hello"),
        Handler({
            let t5 = Greeter {
                greeting: GoString::lit("Hello"),
            };
            let r = t5;
            Func::method(move |a0: Request| -> (GoString, error) { Greeter::Greet(r, a0) })
        }),
    );
    Router::Handle(
        router,
        GoString::lit("/ticket"),
        Handler(Func::from(move |mut req: Request| -> (GoString, error) {
            return (
                {
                    let a6 = Iface::new(strings::ToUpper(req.User));
                    let a7 = Iface::new(ticket.get()());
                    fmt::Sprintf(
                        GoString::lit("%s has ticket %d"),
                        Variadic(Slice::from(vec![a6, a7])),
                    )
                },
                <error as Zero>::zero(),
            );
        })),
    );
    for (k8, v9) in Slice::from(vec![
        Request {
            Path: GoString::lit("/api/hello"),
            User: GoString::lit("ada"),
        },
        Request {
            Path: GoString::lit("/api/ticket"),
            User: GoString::lit("ada"),
        },
        Request {
            Path: GoString::lit("/api/ticket"),
            User: GoString::lit("grace"),
        },
        Request {
            Path: GoString::lit("/api/ticket"),
            ..Zero::zero()
        },
        Request {
            Path: GoString::lit("/missing"),
            ..Zero::zero()
        },
    ])
    .range()
    {
        let mut req: Request = v9;
        fmt::Println(Variadic(Slice::from(vec![Iface::new(Router::Serve(
            router, req,
        ))])));
    }
    {
        let a10 = Iface::new(counts.get(&GoString::lit("/api/hello")));
        let a11 = Iface::new(counts.get(&GoString::lit("/api/ticket")));
        let a12 = Iface::new(counts.len());
        fmt::Println(Variadic(Slice::from(vec![a10, a11, a12])))
    };
    let mut later: Slice<Func<dyn Fn() + Send + Sync>> =
        <Slice<Func<dyn Fn() + Send + Sync>> as Zero>::zero();
    {
        let i: Ptr<isize> = Ptr::new_zero();
        let mut i = i;
        while i.load() < 3isize {
            later = {
                let a13 = Func::from(move || -> () {
                    fmt::Print(Variadic(Slice::from(vec![
                        Iface::new(i.load()),
                        Iface::new(GoString::lit(" ")),
                    ])));
                });
                later.append(&[a13])
            };
            i = Ptr::new(i.load());
            {
                let value = (i.load() + 1isize);
                i.store(value);
            }
        }
    }
    for (k14, v15) in later.range() {
        let mut f: Func<dyn Fn() + Send + Sync> = v15;
        f.get()();
    }
    fmt::Println(Variadic(Slice::nil()));
}

go_struct!(Request { Path, User } compare { Path: GoString, User: GoString });
impl GoType for Request {
    fn go_type() -> &'static gort::Type {
        gort::describe_comparable::<Self>(
            "main.Request",
            "main",
            gort::Kind::Struct,
            32,
            || vec![],
            gort::Parts::Struct(|| {
                vec![
                    gort::Field::new::<GoString>(
                        "Path",
                        std::mem::offset_of!(Self, Path),
                        true,
                        false,
                        "",
                    ),
                    gort::Field::new::<GoString>(
                        "User",
                        std::mem::offset_of!(Self, User),
                        true,
                        false,
                        "",
                    ),
                ]
            }),
        )
    }
    fn ptr_methods() -> Vec<gort::Method> {
        vec![]
    }
}

go_newtype!(
    Handler,
    Func<dyn Fn(Request) -> (GoString, error) + Send + Sync>
);
impl GoType for Handler {
    fn go_type() -> &'static gort::Type {
        gort::describe::<Self>(
            "main.Handler",
            "main",
            gort::Kind::Func,
            8,
            || vec![],
            gort::Parts::func::<Func<dyn Fn(Request) -> (GoString, error) + Send + Sync>>(),
        )
    }
    fn ptr_methods() -> Vec<gort::Method> {
        vec![]
    }
}

go_newtype!(Middleware, Func<dyn Fn(Handler) -> Handler + Send + Sync>);
impl GoType for Middleware {
    fn go_type() -> &'static gort::Type {
        gort::describe::<Self>(
            "main.Middleware",
            "main",
            gort::Kind::Func,
            8,
            || vec![],
            gort::Parts::func::<Func<dyn Fn(Handler) -> Handler + Send + Sync>>(),
        )
    }
    fn ptr_methods() -> Vec<gort::Method> {
        vec![]
    }
}

go_newtype!(Option_, Func<dyn Fn(Ptr<Router>) + Send + Sync>);
impl GoType for Option_ {
    fn go_type() -> &'static gort::Type {
        gort::describe::<Self>(
            "main.Option",
            "main",
            gort::Kind::Func,
            8,
            || vec![],
            gort::Parts::func::<Func<dyn Fn(Ptr<Router>) + Send + Sync>>(),
        )
    }
    fn ptr_methods() -> Vec<gort::Method> {
        vec![]
    }
}

go_struct!(Router {
    routes,
    chain,
    prefix,
    onError
});
impl GoType for Router {
    fn go_type() -> &'static gort::Type {
        gort::describe::<Self>(
            "main.Router",
            "main",
            gort::Kind::Struct,
            56,
            || vec![],
            gort::Parts::Struct(|| {
                vec![
                    gort::Field::new::<Map<GoString, Handler>>(
                        "routes",
                        std::mem::offset_of!(Self, routes),
                        false,
                        false,
                        "",
                    ),
                    gort::Field::new::<Slice<Middleware>>(
                        "chain",
                        std::mem::offset_of!(Self, chain),
                        false,
                        false,
                        "",
                    ),
                    gort::Field::new::<GoString>(
                        "prefix",
                        std::mem::offset_of!(Self, prefix),
                        false,
                        false,
                        "",
                    ),
                    gort::Field::new::<Func<dyn Fn(error) -> GoString + Send + Sync>>(
                        "onError",
                        std::mem::offset_of!(Self, onError),
                        false,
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
                "Handle(string, main.Handler)",
                __Router_ptr_Handle as fn(&gort::Val, GoString, Handler) -> (),
            ),
            gort::Method::of::<Ptr<Self>, _>(
                "Serve(main.Request) string",
                __Router_ptr_Serve as fn(&gort::Val, Request) -> GoString,
            ),
        ]
    }
}
fn __Router_ptr_Handle(r: &gort::Val, a0: GoString, a1: Handler) -> () {
    Router::Handle(*r.downcast_ref::<Ptr<Router>>().unwrap(), a0, a1)
}
fn __Router_ptr_Serve(r: &gort::Val, a0: Request) -> GoString {
    Router::Serve(*r.downcast_ref::<Ptr<Router>>().unwrap(), a0)
}

go_struct!(Greeter { greeting } compare { greeting: GoString });
impl GoType for Greeter {
    fn go_type() -> &'static gort::Type {
        gort::describe_comparable::<Self>(
            "main.Greeter",
            "main",
            gort::Kind::Struct,
            16,
            || {
                vec![gort::Method::of::<Self, _>(
                    "Greet(main.Request) (string, error)",
                    __Greeter_Greet as fn(&gort::Val, Request) -> (GoString, error),
                )]
            },
            gort::Parts::Struct(|| {
                vec![gort::Field::new::<GoString>(
                    "greeting",
                    std::mem::offset_of!(Self, greeting),
                    false,
                    false,
                    "",
                )]
            }),
        )
    }
    fn ptr_methods() -> Vec<gort::Method> {
        vec![gort::Method::of::<Ptr<Self>, _>(
            "Greet(main.Request) (string, error)",
            __Greeter_ptr_Greet as fn(&gort::Val, Request) -> (GoString, error),
        )]
    }
}
fn __Greeter_Greet(r: &gort::Val, a0: Request) -> (GoString, error) {
    Greeter::Greet(*r.downcast_ref::<Greeter>().unwrap(), a0)
}
fn __Greeter_ptr_Greet(r: &gort::Val, a0: Request) -> (GoString, error) {
    Greeter::Greet(
        (*r.downcast_ref::<Ptr<Greeter>>().unwrap()).load_receiver("main.Greeter.Greet", "Greeter"),
        a0,
    )
}
