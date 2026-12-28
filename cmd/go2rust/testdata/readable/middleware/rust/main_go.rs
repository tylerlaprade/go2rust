// Translated from Go by go2rust.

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
    return Option(gort::func!(move |mut r: Ptr<Router>| -> () {
        set!(r.prefix = prefix);
    }));
}

pub fn WithMiddleware(Variadic(mut chain): Variadic<Middleware>) -> Option {
    return Option(gort::func!(move |mut r: Ptr<Router>| -> () {
        set!(r.chain = get!(r.chain).append_slice(&chain));
    }));
}

pub fn NewRouter(Variadic(mut options): Variadic<Option>) -> Ptr<Router> {
    let mut r: Ptr<Router> = Ptr::new(Router {
        routes: gort::Map::<GoString, Handler>::new(),
        onError: gort::func!(move |mut err: error| -> GoString {
            return GoString::lit("error: ") + error::Error(&err);
        }),
        ..Zero::zero()
    });
    for (_, mut option) in options.range() {
        option.0.get()(r);
    }
    return r;
}

impl Router {
    pub fn Handle(mut r: Ptr<Router>, mut path: GoString, mut handler: Handler) {
        {
            let mut i: isize = get!(r.chain).len() - 1isize;
            while i >= 0isize {
                handler = get!(r.chain[i]).0.get()(handler);
                i -= 1isize;
            }
        }
        set!(r.routes[get!(r.prefix) + path] = handler);
    }
}

impl Router {
    pub fn Serve(mut r: Ptr<Router>, mut req: Request) -> GoString {
        let (mut handler, mut ok): (Handler, bool) = get!(r.routes).get_ok(&req.Path);
        if !ok {
            return GoString::lit("not found");
        }
        let (mut body, mut err): (GoString, error) = handler.0.get()(req);
        if !err.is_nil() {
            return get!(r.onError).get()(err);
        }
        return body;
    }
}

pub fn counting(mut counts: gort::Map<GoString, isize>) -> Middleware {
    return Middleware(gort::func!(move |mut next: Handler| -> Handler {
        return Handler(gort::func!(move |mut req: Request| -> (GoString, error) {
            counts.update(req.Path, |old| old + 1isize);
            return next.0.get()(req);
        }));
    }));
}

pub fn signedIn(mut next: Handler) -> Handler {
    return Handler(gort::func!(move |mut req: Request| -> (GoString, error) {
        if req.User == GoString::lit("") {
            return (
                GoString::lit(""),
                fmt::Errorf(GoString::lit("%s needs a user"), args![req.Path]),
            );
        }
        return next.0.get()(req);
    }));
}

pub fn sequence(mut start: isize) -> gort::Func<dyn Fn() -> isize + Send + Sync> {
    let next: Ptr<isize> = Ptr::new(start);
    return gort::func!(move || -> isize {
        let result0_ = Ptr::<isize>::new_zero();
        defer_scope(|defers| {
            {
                defers.push(concat!(module_path!(), ":1590"), move || {
                    set!(next += 1isize);
                });
            }
            result0_.store(next.load());
            return;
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
            (self.greeting + GoString::lit(", ")) + req.User,
            <error as Zero>::zero(),
        );
    }
}

pub fn main_go() {
    let mut counts: gort::Map<GoString, isize> = gort::Map::<GoString, isize>::new();
    let mut router: Ptr<Router> = NewRouter(variadic![
        WithPrefix(GoString::lit("/api")),
        WithMiddleware(variadic![
            counting(counts),
            Middleware(gort::Func::from(signedIn))
        ])
    ]);
    let mut ticket: gort::Func<dyn Fn() -> isize + Send + Sync> = sequence(100isize);
    Router::Handle(
        router,
        GoString::lit("/hello"),
        Handler({
            let r_ = Greeter {
                greeting: GoString::lit("Hello"),
            };
            gort::method_value!(
                r_,
                move |a0_: Request| -> (GoString, error) { Greeter::Greet(r_, a0_) },
                "(main.Greeter).Greet"
            )
        }),
    );
    Router::Handle(
        router,
        GoString::lit("/ticket"),
        Handler(gort::func!(move |mut req: Request| -> (GoString, error) {
            return (
                fmt::Sprintf(
                    GoString::lit("%s has ticket %d"),
                    args![strings::ToUpper(req.User), ticket.get()()],
                ),
                <error as Zero>::zero(),
            );
        })),
    );
    for (_, mut req) in gort::Slice::from(vec![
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
        fmt::Println(args![Router::Serve(router, req)]);
    }
    fmt::Println(args![
        get!(counts[GoString::lit("/api/hello")]),
        get!(counts[GoString::lit("/api/ticket")]),
        counts.len()
    ]);
    let mut later: gort::Slice<gort::Func<dyn Fn() + Send + Sync>> =
        <gort::Slice<gort::Func<dyn Fn() + Send + Sync>> as Zero>::zero();
    {
        let i: Ptr<isize> = Ptr::new_zero();
        let mut i = i;
        while i.load() < 3isize {
            later = later.append(&[gort::func!(move || -> () {
                fmt::Print(args![i.load(), GoString::lit(" ")]);
            })]);
            i = Ptr::new(i.load());
            set!(i += 1isize);
        }
    }
    for (_, mut f) in later.range() {
        f.get()();
    }
    fmt::Println(Variadic(gort::Slice::nil()));
}
