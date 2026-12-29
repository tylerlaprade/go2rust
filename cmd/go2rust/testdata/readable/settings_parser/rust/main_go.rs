// Translated from Go by go2rust.

use super::*;
use go_errors as errors;
use go_fmt as fmt;
use go_strconv as strconv;
use go_strings as strings;
use go_time as time;
use gort::{prelude::*, Slice};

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
    pub Err: error,
}

impl LineError {
    pub fn Error(self) -> GoString {
        "line " + strconv::Itoa(self.Line) + ": " + error::Error(&self.Err)
    }

    pub fn Unwrap(self) -> error {
        self.Err
    }
}

/// errNoValue means a line has a name and nothing after it.
pub static errNoValue: Global<error> = Global::new();
pub(crate) fn init_errNoValue_() {
    errNoValue.store(errors::New("no value".into()));
}

pub static defaults: Global<Settings> = Global::new();
pub(crate) fn init_defaults_() {
    defaults.store(Settings {
        Host: "localhost".into(),
        Port: 8080,
        Timeout: time::Duration(30 * time::Second.0),
        ..Zero::zero()
    });
}

pub fn parse(text: GoString) -> (Settings, error) {
    let settings: Ptr<Settings> = Ptr::new_zero();
    let err: Ptr<error> = Ptr::new_zero();
    defer_scope(|defers| {
        settings.store(defaults.load());
        let line: Ptr<isize> = Ptr::new_zero();
        defers.push("main.parse.func1", move || {
            if err.load() != nil() {
                err.store(
                    Iface::new(LineError {
                        Line: line.load(),
                        Err: err.load(),
                    })
                    .to::<error>(),
                );
            }
        });
        for (_, mut raw) in strings::Split(text, "\n".into()).range() {
            set!(line += 1);
            (raw, _, _) = strings::Cut(raw, "#".into());
            raw = strings::TrimSpace(raw);
            if raw == "" {
                continue;
            }
            let (key, value, found): (GoString, GoString, bool) = strings::Cut(raw, "=".into());
            if !found {
                err.store(errNoValue.load());
                return;
            }
            {
                let err__: error =
                    Settings::set(settings, strings::TrimSpace(key), strings::TrimSpace(value));
                if err__ != nil() {
                    err.store(err__);
                    return;
                }
            }
        }
        err.store(nil());
    });
    (settings.load(), err.load())
}

impl Settings {
    pub fn set(s: Ptr<Settings>, key: GoString, value: GoString) -> error {
        let mut err: error = nil();
        let tag1 = strings::ToLower(key);
        if tag1 == "host" {
            set!(s.Host = value);
        } else if tag1 == "port" {
            let (v2, v3) = strconv::Atoi(value);
            set!(s.Port = v2);
            err = v3;
            if err == nil() && (get!(s.Port) < 1 || get!(s.Port) > 65535) {
                err = fmt::Errorf("port %d out of range".into(), args![get!(s.Port)]);
            }
        } else if tag1 == "debug" || tag1 == "verbose" {
            let (v4, v5) = strconv::ParseBool(value);
            set!(s.Debug = v4);
            err = v5;
        } else if tag1 == "timeout" {
            let (v6, v7) = time::ParseDuration(value);
            set!(s.Timeout = v6);
            err = v7;
        } else if tag1 == "tags" {
            for (_, tag) in strings::Split(value, ",".into()).range() {
                let trimSpace1: GoString = strings::TrimSpace(tag);
                set!(s.Tags = get!(s.Tags).append(&[trimSpace1]));
            }
        } else {
            err = fmt::Errorf("unknown setting %q".into(), args![key]);
        }
        err
    }
}

pub fn mustParse(text: GoString) -> Settings {
    let (settings, err): (Settings, error) = parse(text);
    if err != nil() {
        go_panic(err.to_any());
    }
    settings
}

pub fn r#try(text: GoString) {
    let recover_frame = gort::panic::deferred_frame_of("main.try", self::r#try);
    defer_scope(|defers| {
        defers.push("main.try.func1", move || {
            let recover_frame = gort::panic::deferred_frame("main.try.func1");
            {
                let r: Iface = gort::panic::recover(recover_frame);
                if r != nil() {
                    fmt::Println(variadic![Iface::new(GoString::lit("recovered:")), r]);
                }
            }
        });
        fmt::Printf("%+v\n".into(), args![mustParse(text)]);
    });
}

pub fn main_go() {
    r#try("host = example.com\nport=443 # https\n\ndebug = true\ntags = a, b ,c".into());
    r#try("timeout = 1m30s".into());
    r#try("port = 70000".into());
    r#try("host = x\nport = many".into());
    r#try("color = red".into());
    let (_, err): (_, error) = parse("host = x\nnonsense".into());
    let r#where: Ptr<LineError> = Ptr::new_zero();
    fmt::Println(args![
        errors::Is(err, errNoValue.load()),
        errors::As(err, Iface::new(r#where)),
        get!(r#where.Line)
    ]);
}
