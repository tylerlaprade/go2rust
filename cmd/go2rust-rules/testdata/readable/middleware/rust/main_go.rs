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
pub struct Handler(pub gort::Func<dyn Fn(Request) -> (GoString, error) + Send + Sync>);

#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Middleware(pub gort::Func<dyn Fn(Handler) -> Handler + Send + Sync>);

#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Option(pub gort::Func<dyn Fn(Ptr<Router>) + Send + Sync>);

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Router {
    pub routes: gort::Map<GoString, Handler>,
    pub chain: gort::Slice<Middleware>,
    pub prefix: GoString,
    pub onError: gort::Func<dyn Fn(error) -> GoString + Send + Sync>,
}

pub fn WithPrefix(mut prefix: GoString) -> Option {
    return Option(gort::Func::from(move |mut r: Ptr<Router>| -> () {
        r.with_mut(|v_| v_.prefix = prefix);
    }));
}

pub fn WithMiddleware(Variadic(mut chain): Variadic<Middleware>) -> Option {
    return Option(gort::Func::from(move |mut r: Ptr<Router>| -> () {
        {
            let value = {
                let t1 = r.with(|v_| v_.chain);
                t1.append_slice(&chain)
            };
            r.with_mut(|v_| v_.chain = value)
        };
    }));
}

pub fn NewRouter(Variadic(mut options): Variadic<Option>) -> Ptr<Router> {
    let mut r: Ptr<Router> = Ptr::new(Router {
        routes: gort::Map::<GoString, Handler>::new(),
        onError: gort::Func::from(move |mut err: error| -> GoString {
            return (GoString::lit("error: ") + error::Error(&err));
        }),
        ..Zero::zero()
    });
    for (k1, v2) in options.range() {
        let mut option: Option = v2;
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

pub fn counting(mut counts: gort::Map<GoString, isize>) -> Middleware {
    return Middleware(gort::Func::from(move |mut next: Handler| -> Handler {
        return Handler(gort::Func::from(
            move |mut req: Request| -> (GoString, error) {
                counts.update(req.Path, |old| (old + 1isize));
                return next.0.get()(req);
            },
        ));
    }));
}

pub fn signedIn(mut next: Handler) -> Handler {
    return Handler(gort::Func::from(
        move |mut req: Request| -> (GoString, error) {
            if req.User == GoString::lit("") {
                return (
                    GoString::lit(""),
                    fmt::Errorf(
                        GoString::lit("%s needs a user"),
                        Variadic(gort::Slice::from(vec![Iface::new(req.Path)])),
                    ),
                );
            }
            return next.0.get()(req);
        },
    ));
}

pub fn sequence(mut start: isize) -> gort::Func<dyn Fn() -> isize + Send + Sync> {
    let next: Ptr<isize> = Ptr::new(start);
    return gort::Func::from(move || -> isize {
        let result0_ = Ptr::<isize>::new_zero();
        defer_scope(|defers| {
            {
                defers.push(std::boxed::Box::new(move || {
                    gort::panic::deferred(Some(concat!(module_path!(), ":1590")));
                    {
                        let value = (next.load() + 1isize);
                        next.store(value);
                    }
                }));
            }
            {
                let r1 = next.load();
                result0_.store(r1);
                return;
            }
        });
        result0_.load()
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
    let mut counts: gort::Map<GoString, isize> = gort::Map::<GoString, isize>::new();
    let mut router: Ptr<Router> = {
        let a1 = WithPrefix(GoString::lit("/api"));
        let a4 = {
            let a2 = counting(counts);
            let a3 = Middleware(gort::Func::from(signedIn));
            WithMiddleware(Variadic(gort::Slice::from(vec![a2, a3])))
        };
        NewRouter(Variadic(gort::Slice::from(vec![a1, a4])))
    };
    let mut ticket: gort::Func<dyn Fn() -> isize + Send + Sync> = sequence(100isize);
    Router::Handle(
        router,
        GoString::lit("/hello"),
        Handler({
            let t5 = Greeter {
                greeting: GoString::lit("Hello"),
            };
            let r_ = t5;
            gort::Func::method(
                "(main.Greeter).Greet",
                move |a0_: Request| -> (GoString, error) { Greeter::Greet(r_, a0_) },
            )
        }),
    );
    Router::Handle(
        router,
        GoString::lit("/ticket"),
        Handler(gort::Func::from(
            move |mut req: Request| -> (GoString, error) {
                return (
                    {
                        let a6 = Iface::new(strings::ToUpper(req.User));
                        let a7 = Iface::new(ticket.get()());
                        fmt::Sprintf(
                            GoString::lit("%s has ticket %d"),
                            Variadic(gort::Slice::from(vec![a6, a7])),
                        )
                    },
                    <error as Zero>::zero(),
                );
            },
        )),
    );
    for (k8, v9) in gort::Slice::from(vec![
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
        fmt::Println(Variadic(gort::Slice::from(vec![Iface::new(
            Router::Serve(router, req),
        )])));
    }
    {
        let a10 = Iface::new(counts.get(&GoString::lit("/api/hello")));
        let a11 = Iface::new(counts.get(&GoString::lit("/api/ticket")));
        let a12 = Iface::new(counts.len());
        fmt::Println(Variadic(gort::Slice::from(vec![a10, a11, a12])))
    };
    let mut later: gort::Slice<gort::Func<dyn Fn() + Send + Sync>> =
        <gort::Slice<gort::Func<dyn Fn() + Send + Sync>> as Zero>::zero();
    {
        let i: Ptr<isize> = Ptr::new_zero();
        let mut i = i;
        while i.load() < 3isize {
            later = {
                let a13 = gort::Func::from(move || -> () {
                    fmt::Print(Variadic(gort::Slice::from(vec![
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
        let mut f: gort::Func<dyn Fn() + Send + Sync> = v15;
        f.get()();
    }
    fmt::Println(Variadic(gort::Slice::nil()));
}

go_metadata! {
    struct Request("main.Request", "main", 32, comparable) {
        exported Path: GoString,
        exported User: GoString,
    }
}

go_metadata! {
    newtype Handler("main.Handler", "main", 8, plain, Func)
    gort::Func<dyn Fn(Request) -> (GoString, error) + Send + Sync> => gort::Parts::func::<gort::Func<dyn Fn(Request) -> (GoString, error) + Send + Sync>>();
}

go_metadata! {
    newtype Middleware("main.Middleware", "main", 8, plain, Func)
    gort::Func<dyn Fn(Handler) -> Handler + Send + Sync> => gort::Parts::func::<gort::Func<dyn Fn(Handler) -> Handler + Send + Sync>>();
}

go_metadata! {
    newtype Option("main.Option", "main", 8, plain, Func)
    gort::Func<dyn Fn(Ptr<Router>) + Send + Sync> => gort::Parts::func::<gort::Func<dyn Fn(Ptr<Router>) + Send + Sync>>();
}

go_metadata! {
    struct Router("main.Router", "main", 56, plain) {
        private routes: gort::Map<GoString, Handler>,
        private chain: gort::Slice<Middleware>,
        private prefix: GoString,
        private onError: gort::Func<dyn Fn(error) -> GoString + Send + Sync>,
    }
    pointer Handle(a0_: GoString, a1_: Handler) -> () = "Handle(string, main.Handler)";
    pointer Serve(a0_: Request) -> GoString = "Serve(main.Request) string";
}

go_metadata! {
    struct Greeter("main.Greeter", "main", 16, comparable) {
        private greeting: GoString,
    }
    value Greet(a0_: Request) -> (GoString, error) = "Greet(main.Request) (string, error)";
}
