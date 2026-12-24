// Translated from Go by go2rust.

use super::*;
use gort::prelude::*;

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
