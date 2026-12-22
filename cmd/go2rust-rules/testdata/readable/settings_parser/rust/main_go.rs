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
use go_errors as errors;
use go_fmt as fmt;
use go_strconv as strconv;
use go_strings as strings;
use go_time as time;
use gort::prelude::*;

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Settings {
    pub Host: GoString,
    /// Port is where the server listens. Zero picks a free one.
    pub Port: isize,
    pub Debug: bool,
    pub Timeout: time::Duration,
    pub Tags: Slice<GoString>,
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct LineError {
    pub Line: isize,
    pub Err_: error,
}

impl LineError {
    pub fn Error(mut self) -> GoString {
        return (((GoString::lit("line ") + strconv::Itoa(self.Line)) + GoString::lit(": "))
            + error::Error(&self.Err_));
    }
}

impl LineError {
    pub fn Unwrap(mut self) -> error {
        return self.Err_;
    }
}

/// errNoValue means a line has a name and nothing after it.
pub fn errNoValue() -> Ptr<error> {
    static V: std::sync::OnceLock<Ptr<error>> = std::sync::OnceLock::new();
    *V.get_or_init(|| Ptr::<error>::new_zero())
}
pub(crate) fn init_errNoValue() {
    errNoValue().store(errors::New(GoString::lit("no value")));
}

pub fn defaults() -> Ptr<Settings> {
    static V: std::sync::OnceLock<Ptr<Settings>> = std::sync::OnceLock::new();
    *V.get_or_init(|| Ptr::<Settings>::new_zero())
}
pub(crate) fn init_defaults() {
    defaults().store(Settings {
        Host: GoString::lit("localhost"),
        Port: 8080isize,
        Timeout: time::Duration(30000000000i64),
        ..Zero::zero()
    });
}

pub fn parse(mut text: GoString) -> (Settings, error) {
    let settings: Ptr<Settings> = Ptr::new_zero();
    let err: Ptr<error> = Ptr::new_zero();
    defer_scope(|defers| {
        settings.store(defaults().load());
        let line: Ptr<isize> = Ptr::new_zero();
        {
            defers.push(Box::new(move || {
                gort::panic::deferred(Some(concat!(module_path!(), ":725")));
                if !err.load().is_nil() {
                    err.store(
                        Iface::new(LineError {
                            Line: line.load(),
                            Err_: err.load(),
                        })
                        .to::<error>(),
                    );
                }
            }));
        }
        for (k1, v2) in strings::Split(text, GoString::lit("\n")).range() {
            let mut raw: GoString = v2;
            {
                let value3 = (line.load() + 1isize);
                line.store(value3);
            }
            {
                let (v4, v5, v6) = strings::Cut(raw, GoString::lit("#"));
                raw = v4;
            }
            raw = strings::TrimSpace(raw);
            if raw == GoString::lit("") {
                continue;
            }
            let (mut key, mut value, mut found): (GoString, GoString, bool) =
                strings::Cut(raw, GoString::lit("="));
            if !found {
                {
                    let r7 = settings.load();
                    let r8 = errNoValue().load();
                    settings.store(r7);
                    err.store(r8);
                    return;
                }
            }
            let mut trimSpace1: GoString = strings::TrimSpace(key);
            let mut trimSpace2: GoString = strings::TrimSpace(value);
            {
                let mut err_: error = Settings::set(settings, trimSpace1, trimSpace2);
                if !err_.is_nil() {
                    {
                        let r9 = settings.load();
                        let r10 = err_;
                        settings.store(r9);
                        err.store(r10);
                        return;
                    }
                }
            }
        }
        {
            let r11 = settings.load();
            let r12 = <error as Zero>::zero();
            settings.store(r11);
            err.store(r12);
            return;
        }
    });
    (settings.load(), err.load())
}

impl Settings {
    pub fn set(mut s: Ptr<Settings>, mut key: GoString, mut value: GoString) -> error {
        let mut err: error = <error as Zero>::zero();
        {
            let tag1 = strings::ToLower(key);
            if tag1 == GoString::lit("host") {
                s.with_mut(|v_| v_.Host = value);
            } else if tag1 == GoString::lit("port") {
                {
                    let (v3, v4) = strconv::Atoi(value);
                    {
                        let value2 = v3;
                        s.with_mut(|v_| v_.Port = value2)
                    };
                    err = v4;
                }
                if err.is_nil()
                    && ((s.with(|v_| v_.Port) < 1isize) || (s.with(|v_| v_.Port) > 65535isize))
                {
                    err = fmt::Errorf(
                        GoString::lit("port %d out of range"),
                        Variadic(Slice::from(vec![Iface::new(s.with(|v_| v_.Port))])),
                    );
                }
            } else if tag1 == GoString::lit("debug") || tag1 == GoString::lit("verbose") {
                {
                    let (v6, v7) = strconv::ParseBool(value);
                    {
                        let value5 = v6;
                        s.with_mut(|v_| v_.Debug = value5)
                    };
                    err = v7;
                }
            } else if tag1 == GoString::lit("timeout") {
                {
                    let (v9, v10) = time::ParseDuration(value);
                    {
                        let value8 = v9;
                        s.with_mut(|v_| v_.Timeout = value8)
                    };
                    err = v10;
                }
            } else if tag1 == GoString::lit("tags") {
                for (k11, v12) in strings::Split(value, GoString::lit(",")).range() {
                    let mut tag: GoString = v12;
                    let mut trimSpace1: GoString = strings::TrimSpace(tag);
                    {
                        let value14 = {
                            let t13 = s.with(|v_| v_.Tags);
                            t13.append(&[trimSpace1])
                        };
                        s.with_mut(|v_| v_.Tags = value14)
                    };
                }
            } else {
                err = fmt::Errorf(
                    GoString::lit("unknown setting %q"),
                    Variadic(Slice::from(vec![Iface::new(key)])),
                );
            }
        }
        return err;
    }
}

pub fn mustParse(mut text: GoString) -> Settings {
    let (mut settings, mut err): (Settings, error) = parse(text);
    if !err.is_nil() {
        go_panic(err.to_any());
    }
    return settings;
}

pub fn r#try(mut text: GoString) {
    let recover_frame = gort::panic::deferred_frame_of("main.try", self::r#try);
    defer_scope(|defers| {
        {
            defers.push(Box::new(move || {
                gort::panic::deferred(Some(concat!(module_path!(), ":1941")));
                let recover_frame = gort::panic::deferred_frame(concat!(module_path!(), ":1941"));
                {
                    let mut r: Iface = gort::panic::recover(recover_frame);
                    if !r.is_nil() {
                        fmt::Println(Variadic(Slice::from(vec![
                            Iface::new(GoString::lit("recovered:")),
                            r,
                        ])));
                    }
                }
            }));
        }
        fmt::Printf(
            GoString::lit("%+v\n"),
            Variadic(Slice::from(vec![Iface::new(mustParse(text))])),
        );
    });
}

pub fn main_go() {
    r#try(GoString::lit(
        "host = example.com\nport=443 # https\n\ndebug = true\ntags = a, b ,c",
    ));
    r#try(GoString::lit("timeout = 1m30s"));
    r#try(GoString::lit("port = 70000"));
    r#try(GoString::lit("host = x\nport = many"));
    r#try(GoString::lit("color = red"));
    let (_, mut err): (_, error) = parse(GoString::lit("host = x\nnonsense"));
    let r#where: Ptr<LineError> = Ptr::new_zero();
    {
        let a1 = Iface::new(errors::Is(err, errNoValue().load()));
        let a2 = Iface::new(errors::As(err, Iface::new(r#where)));
        let a3 = Iface::new(r#where.with(|v_| v_.Line));
        fmt::Println(Variadic(Slice::from(vec![a1, a2, a3])))
    };
}

go_struct!(Settings {
    Host,
    Port,
    Debug,
    Timeout,
    Tags
});
impl GoType for Settings {
    fn go_type() -> &'static gort::Type {
        gort::describe::<Self>(
            "main.Settings",
            "main",
            gort::Kind::Struct,
            64,
            || vec![],
            gort::Parts::Struct(|| {
                vec![
                    gort::Field::new::<GoString>(
                        "Host",
                        std::mem::offset_of!(Self, Host),
                        true,
                        false,
                        "",
                    ),
                    gort::Field::new::<isize>(
                        "Port",
                        std::mem::offset_of!(Self, Port),
                        true,
                        false,
                        "",
                    ),
                    gort::Field::new::<bool>(
                        "Debug",
                        std::mem::offset_of!(Self, Debug),
                        true,
                        false,
                        "",
                    ),
                    gort::Field::new::<time::Duration>(
                        "Timeout",
                        std::mem::offset_of!(Self, Timeout),
                        true,
                        false,
                        "",
                    ),
                    gort::Field::new::<Slice<GoString>>(
                        "Tags",
                        std::mem::offset_of!(Self, Tags),
                        true,
                        false,
                        "",
                    ),
                ]
            }),
        )
    }
    fn ptr_methods() -> Vec<gort::Method> {
        vec![gort::Method::of::<Ptr<Self>, _>(
            "main.set(string, string) error",
            __Settings_ptr_set as fn(&gort::Val, GoString, GoString) -> error,
        )]
    }
}
fn __Settings_ptr_set(r: &gort::Val, a0: GoString, a1: GoString) -> error {
    Settings::set(*r.downcast_ref::<Ptr<Settings>>().unwrap(), a0, a1)
}

go_struct!(LineError { Line, Err_ } compare { Line: isize, Err_: error });
impl GoType for LineError {
    fn go_type() -> &'static gort::Type {
        gort::describe_comparable::<Self>(
            "main.LineError",
            "main",
            gort::Kind::Struct,
            24,
            || {
                vec![
                    gort::Method::of::<Self, _>(
                        "Error() string",
                        __LineError_Error as fn(&gort::Val) -> GoString,
                    ),
                    gort::Method::of::<Self, _>(
                        "Unwrap() error",
                        __LineError_Unwrap as fn(&gort::Val) -> error,
                    ),
                ]
            },
            gort::Parts::Struct(|| {
                vec![
                    gort::Field::new::<isize>(
                        "Line",
                        std::mem::offset_of!(Self, Line),
                        true,
                        false,
                        "",
                    ),
                    gort::Field::new::<error>(
                        "Err",
                        std::mem::offset_of!(Self, Err_),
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
                "Error() string",
                __LineError_ptr_Error as fn(&gort::Val) -> GoString,
            ),
            gort::Method::of::<Ptr<Self>, _>(
                "Unwrap() error",
                __LineError_ptr_Unwrap as fn(&gort::Val) -> error,
            ),
        ]
    }
}
fn __LineError_Error(r: &gort::Val) -> GoString {
    LineError::Error(*r.downcast_ref::<LineError>().unwrap())
}
fn __LineError_Unwrap(r: &gort::Val) -> error {
    LineError::Unwrap(*r.downcast_ref::<LineError>().unwrap())
}
fn __LineError_ptr_Error(r: &gort::Val) -> GoString {
    LineError::Error(
        (*r.downcast_ref::<Ptr<LineError>>().unwrap())
            .load_receiver("main.LineError.Error", "LineError"),
    )
}
fn __LineError_ptr_Unwrap(r: &gort::Val) -> error {
    LineError::Unwrap(
        (*r.downcast_ref::<Ptr<LineError>>().unwrap())
            .load_receiver("main.LineError.Unwrap", "LineError"),
    )
}
