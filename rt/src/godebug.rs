use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::Mutex;

use crate::func::Func;
use crate::string::GoString;

mod table;
use table::{CHANGED, COUNTED, REMOVED};

pub(crate) type Update = Func<dyn Fn(GoString, GoString) + Send + Sync>;

static OF_THE_PROGRAM: Mutex<Option<GoString>> = Mutex::new(None);
static OF_THE_ENVIRONMENT: Mutex<Option<GoString>> = Mutex::new(None);
static UPDATE: Mutex<Option<Update>> = Mutex::new(None);

static PANIC_NIL: AtomicI32 = AtomicI32::new(0);
pub(crate) static TRACEBACK_LABELS: AtomicI32 = AtomicI32::new(1);
pub(crate) static CONTAINER_MAX_PROCS: AtomicI32 = AtomicI32::new(1);
pub(crate) static UPDATE_MAX_PROCS: AtomicI32 = AtomicI32::new(1);

static STAY_AS_AT_START: [(&str, &AtomicI32); 2] = [("containermaxprocs", &CONTAINER_MAX_PROCS), ("updatemaxprocs", &UPDATE_MAX_PROCS)];
static CHANGE_WHILE_RUNNING: [(&str, &AtomicI32); 2] = [("panicnil", &PANIC_NIL), ("tracebacklabels", &TRACEBACK_LABELS)];

type Count = Func<dyn Fn() -> u64 + Send + Sync>;
type CountOne = Func<dyn Fn() + Send + Sync>;

static COUNTS: Mutex<Vec<(GoString, Count)>> = Mutex::new(Vec::new());
static COUNT_A_PANIC_WITH_NIL: Mutex<Option<CountOne>> = Mutex::new(None);

pub(crate) fn count_with(metric: GoString, count: Count) {
    COUNTS.lock().unwrap().push((metric, count));
}

pub(crate) fn is_a_count(metric: &str) -> bool {
    metric.strip_prefix("/godebug/non-default-behavior/").and_then(|rest| rest.strip_suffix(":events")).is_some_and(|setting| COUNTED.contains(&setting))
}

pub(crate) fn count(metric: &GoString) -> Option<u64> {
    let count = COUNTS.lock().unwrap().iter().find(|(name, _)| name == metric).map(|(_, count)| *count)?;
    Some(count.get()())
}

pub(crate) fn count_panics_with_nil(count_one: CountOne) {
    *COUNT_A_PANIC_WITH_NIL.lock().unwrap() = Some(count_one);
}

pub(crate) fn panics_with_nil() -> bool {
    if PANIC_NIL.load(Ordering::SeqCst) != 1 {
        return false;
    }
    let count_one = *COUNT_A_PANIC_WITH_NIL.lock().unwrap();
    if let Some(count_one) = count_one {
        count_one.get()();
    }
    true
}

pub struct Defaults;

pub fn defaults_of_go(version: &str) -> Defaults {
    let minor: u32 = version.strip_prefix("1.").and_then(|minor| minor.parse().ok()).expect("a version such as 1.20");
    let settings: Vec<_> = CHANGED.iter().filter(|(_, changed, _)| minor < *changed).map(|(name, _, old)| format!("{name}={old}")).collect();
    link(&settings)
}

impl Defaults {
    pub fn with(self, setting: &str) -> Defaults {
        fn name(setting: &str) -> &str {
            setting.split('=').next().unwrap_or(setting)
        }
        let linked = String::from_utf8_lossy(of_the_program().as_bytes()).into_owned();
        let mut settings: Vec<_> = linked.split(',').filter(|s| !s.is_empty() && name(s) != name(setting)).map(String::from).collect();
        settings.push(setting.to_string());
        settings.sort_by(|a, b| name(a).cmp(name(b)));
        link(&settings)
    }
}

fn link(settings: &[String]) -> Defaults {
    *OF_THE_PROGRAM.lock().unwrap() = Some(GoString::from_str(&settings.join(",")));
    Defaults
}

fn of_the_program() -> GoString {
    (*OF_THE_PROGRAM.lock().unwrap()).unwrap_or(GoString::lit(""))
}

fn of_the_environment() -> GoString {
    (*OF_THE_ENVIRONMENT.lock().unwrap()).unwrap_or(GoString::lit(""))
}

fn settings(text: &[u8]) -> impl DoubleEndedIterator<Item = (&[u8], &[u8])> {
    text.split(|b| *b == b',').filter_map(|setting| {
        let equals = setting.iter().position(|b| *b == b'=')?;
        Some((&setting[..equals], &setting[equals + 1..]))
    })
}

fn number(value: &[u8]) -> Option<i32> {
    std::str::from_utf8(value).ok()?.parse().ok()
}

fn set(settings: &[(&str, &AtomicI32)], name: &[u8], value: &[u8]) {
    if let (Some((_, setting)), Some(n)) = (settings.iter().find(|(known, _)| known.as_bytes() == name), number(value)) {
        setting.store(n, Ordering::SeqCst);
    }
}

pub(crate) fn read_at_start() {
    let environment = std::env::var_os("GODEBUG").map(|v| GoString::from_vec(v.into_encoded_bytes()));
    *OF_THE_ENVIRONMENT.lock().unwrap() = environment;
    let program = of_the_program();
    let environment = of_the_environment();
    let mut refused = None;
    let mut cgo_check = 1;
    'texts: for text in [program.as_bytes(), environment.as_bytes()] {
        for (name, value) in settings(text) {
            if let Some(removed) = REMOVED.iter().find(|(removed, _, old)| removed.as_bytes() == name && old.iter().any(|old| old.as_bytes() == value)) {
                refused = Some((removed, value));
                continue 'texts;
            }
            match name {
                b"cgocheck" => cgo_check = number(value).unwrap_or(cgo_check),
                b"memprofilerate" => {
                    if let Some(rate) = std::str::from_utf8(value).ok().and_then(|v| v.parse().ok()) {
                        crate::native::runtime::MemProfileRate().store(rate);
                    }
                }
                _ => {
                    set(&STAY_AS_AT_START, name, value);
                    set(&CHANGE_WHILE_RUNNING, name, value);
                }
            }
        }
        if cgo_check > 1 {
            crate::native::fatal(&GoString::lit("cgocheck > 1 mode is no longer supported at runtime. Use GOEXPERIMENT=cgocheck2 at build time instead."));
        }
    }
    if let Some(((name, in_go_1, _), value)) = refused {
        let value = String::from_utf8_lossy(value);
        crate::native::fatal(&GoString::from_str(&format!("removed GODEBUG \"{name}\" set to old value \"{value}\" in environment (https://go.dev/doc/godebug#go-1{in_go_1})")));
    }
}

fn read_again() {
    let program = of_the_program();
    let environment = of_the_environment();
    let mut seen: Vec<&[u8]> = Vec::new();
    for text in [environment.as_bytes(), program.as_bytes()] {
        for (name, value) in settings(text).rev() {
            if !seen.contains(&name) {
                seen.push(name);
                set(&CHANGE_WHILE_RUNNING, name, value);
            }
        }
    }
    for (name, setting) in CHANGE_WHILE_RUNNING {
        if !seen.contains(&name.as_bytes()) {
            setting.store(0, Ordering::SeqCst);
        }
    }
}

fn tell_the_package() {
    let update = *UPDATE.lock().unwrap();
    if let Some(update) = update {
        update.get()(of_the_program(), of_the_environment());
    }
}

pub(crate) fn tell(update: Update) {
    *UPDATE.lock().unwrap() = Some(update);
    tell_the_package();
}

pub(crate) fn environment_changed(settings: Option<GoString>) {
    *OF_THE_ENVIRONMENT.lock().unwrap() = settings;
    read_again();
    tell_the_package();
}
