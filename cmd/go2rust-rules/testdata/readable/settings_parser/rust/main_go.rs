// Translated from Go by go2rust.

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
    pub Tags: gort::Slice<GoString>,
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct LineError {
    pub Line: isize,
    pub Err: error,
}

impl LineError {
    pub fn Error(mut self) -> GoString {
        return ((GoString::lit("line ") + strconv::Itoa(self.Line)) + GoString::lit(": "))
            + error::Error(&self.Err);
    }
}

impl LineError {
    pub fn Unwrap(mut self) -> error {
        return self.Err;
    }
}

/// errNoValue means a line has a name and nothing after it.
pub fn errNoValue() -> Ptr<error> {
    static V: std::sync::OnceLock<Ptr<error>> = std::sync::OnceLock::new();
    *V.get_or_init(|| Ptr::<error>::new_zero())
}
pub(crate) fn init_errNoValue_() {
    errNoValue().store(errors::New(GoString::lit("no value")));
}

pub fn defaults() -> Ptr<Settings> {
    static V: std::sync::OnceLock<Ptr<Settings>> = std::sync::OnceLock::new();
    *V.get_or_init(|| Ptr::<Settings>::new_zero())
}
pub(crate) fn init_defaults_() {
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
            defers.push(concat!(module_path!(), ":725"), move || {
                if !err.load().is_nil() {
                    err.store(
                        Iface::new(LineError {
                            Line: line.load(),
                            Err: err.load(),
                        })
                        .to::<error>(),
                    );
                }
            });
        }
        for (_, mut raw) in strings::Split(text, GoString::lit("\n")).range() {
            set!(line += 1isize);
            (raw, _, _) = strings::Cut(raw, GoString::lit("#"));
            raw = strings::TrimSpace(raw);
            if raw == GoString::lit("") {
                continue;
            }
            let (mut key, mut value, mut found): (GoString, GoString, bool) =
                strings::Cut(raw, GoString::lit("="));
            if !found {
                err.store(errNoValue().load());
                return;
            }
            {
                let mut err__: error =
                    Settings::set(settings, strings::TrimSpace(key), strings::TrimSpace(value));
                if !err__.is_nil() {
                    err.store(err__);
                    return;
                }
            }
        }
        err.store(<error as Zero>::zero());
        return;
    });
    (settings.load(), err.load())
}

impl Settings {
    pub fn set(mut s: Ptr<Settings>, mut key: GoString, mut value: GoString) -> error {
        let mut err: error = <error as Zero>::zero();
        {
            let tag1 = strings::ToLower(key);
            if tag1 == GoString::lit("host") {
                set!(s.Host = value);
            } else if tag1 == GoString::lit("port") {
                {
                    let (v2, v3) = strconv::Atoi(value);
                    set!(s.Port = v2);
                    err = v3;
                }
                if err.is_nil() && ((get!(s.Port) < 1isize) || (get!(s.Port) > 65535isize)) {
                    err = fmt::Errorf(GoString::lit("port %d out of range"), args![get!(s.Port)]);
                }
            } else if tag1 == GoString::lit("debug") || tag1 == GoString::lit("verbose") {
                {
                    let (v4, v5) = strconv::ParseBool(value);
                    set!(s.Debug = v4);
                    err = v5;
                }
            } else if tag1 == GoString::lit("timeout") {
                {
                    let (v6, v7) = time::ParseDuration(value);
                    set!(s.Timeout = v6);
                    err = v7;
                }
            } else if tag1 == GoString::lit("tags") {
                for (_, mut tag) in strings::Split(value, GoString::lit(",")).range() {
                    let mut trimSpace1: GoString = strings::TrimSpace(tag);
                    set!(s.Tags = get!(s.Tags).append(&[trimSpace1]));
                }
            } else {
                err = fmt::Errorf(GoString::lit("unknown setting %q"), args![key]);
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
    recovering_defer_scope(|defers| {
        {
            defers.push(concat!(module_path!(), ":1941"), move || {
                let recover_frame = gort::panic::deferred_frame(concat!(module_path!(), ":1941"));
                {
                    let mut r: Iface = gort::panic::recover(recover_frame);
                    if !r.is_nil() {
                        fmt::Println(variadic![Iface::new(GoString::lit("recovered:")), r]);
                    }
                }
            });
        }
        fmt::Printf(GoString::lit("%+v\n"), args![mustParse(text)]);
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
    fmt::Println(args![
        errors::Is(err, errNoValue().load()),
        errors::As(err, Iface::new(r#where)),
        get!((r#where).Line)
    ]);
}
