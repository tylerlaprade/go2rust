pub const CLOSURE: u32 = 1 << 31;
pub const RUNTIME: u32 = 1 << 30;
pub const CALLS_GO: u32 = 1 << 29;
pub const METHOD: u32 = 1 << 28;
pub const INDEX: u32 = METHOD - 1;
pub const NO_FUNCTION: u32 = INDEX;
pub const MAGIC: &[u8; 4] = b"GOP4";
pub const WHOLE_LINE: u16 = u16::MAX;
pub const HEADER: usize = 16;

pub const CALLS_INTO_GO: [&str; 20] = [
    "run_defers_panicking_",
    "run_defers_exiting_",
    "once_calls_",
    "once_func_calls_",
    "once_func_panics_",
    "once_func_runs_",
    "once_func_panics_again_",
    "once_value_calls_",
    "once_value_panics_",
    "once_value_runs_",
    "once_value_panics_again_",
    "once_values_calls_",
    "once_values_panics_",
    "once_values_runs_",
    "once_values_panics_again_",
    "pool_makes_",
    "map_ranges_",
    "group_calls_",
    "group_panics_",
    "coroutine_starts_",
];

pub const FILES_CALLING_INTO_GO: [&str; 3] = ["src/panic.rs", "src/sched.rs", "native/sync.rs"];

pub fn call_into_go(rust_function: &str) -> Option<u32> {
    let without_type_arguments = rust_function.split('<').next()?;
    CALLS_INTO_GO.iter().position(|name| *name == without_type_arguments).map(|i| i as u32)
}

fn without_type_arguments(name: &str) -> String {
    let mut depth = 0_usize;
    name.chars()
        .filter(|c| match c {
            '<' => {
                depth += 1;
                false
            }
            '>' => {
                depth = depth.saturating_sub(1);
                false
            }
            _ => depth == 0,
        })
        .collect()
}

pub fn frame_flags(name: &str, file: Option<&str>) -> u32 {
    let path = without_type_arguments(name);
    let path = path.split('(').next().unwrap_or_default().trim_end_matches("::");
    let (module, function) = path.rsplit_once("::").unwrap_or(("", path));
    let runtime_file = match module.strip_prefix("gort") {
        Some(module) => format!("src{}.rs", module.replace("::", "/")),
        None if module.is_empty() => file.unwrap_or_default().replace('\\', "/"),
        None => String::new(),
    };
    if function == "through_method_" && runtime_file.ends_with("src/func.rs") {
        return METHOD;
    }
    if path.contains("{closure") || path.contains("::closure$") {
        return CLOSURE;
    }
    let calls_go = call_into_go(function).filter(|_| FILES_CALLING_INTO_GO.iter().any(|file| runtime_file.ends_with(file)));
    calls_go.map_or(0, |i| CALLS_GO | i)
}

pub struct Run {
    pub rust_line: u32,
    pub rust_column: u16,
    pub go_line: u32,
    pub func: Option<u16>,
    pub file: u16,
    pub entry: bool,
}

#[derive(Clone, Copy)]
pub struct File<'a> {
    pub as_compiled: &'a str,
    pub whole: u64,
}

pub struct Table<'a> {
    pub current: bool,
    pub krate: &'a str,
    pub go_file: &'a str,
    pub funcs: Vec<&'a str>,
    pub takes_arguments: Vec<bool>,
    pub items: Vec<&'a str>,
    pub files: Vec<&'a str>,
    pub runs: Vec<Run>,
}

pub fn column(known: Option<u64>) -> u16 {
    known.filter(|c| *c != 0).and_then(|c| u16::try_from(c).ok()).unwrap_or(WHOLE_LINE)
}

impl<'a> Table<'a> {
    fn of_changed_rust() -> Self {
        let whole_file = Run { rust_line: 1, rust_column: 0, go_line: 0, func: Some(0), file: 0, entry: false };
        Table { current: false, krate: "", go_file: "", funcs: vec![""], takes_arguments: vec![false], items: Vec::new(), files: Vec::new(), runs: vec![whole_file] }
    }

    pub fn file(&self, r: &Run) -> &'a str {
        if r.go_line == 0 {
            return "";
        }
        self.files.get(r.file as usize).copied().unwrap_or(self.go_file)
    }
}

fn number(bytes: &mut &[u8]) -> Option<u32> {
    Some(u32::from_le_bytes(bytes.split_off(..4)?.try_into().ok()?))
}

fn string<'a>(bytes: &mut &'a [u8]) -> Option<&'a str> {
    let n = number(bytes)? as usize;
    std::str::from_utf8(bytes.split_off(..n)?).ok()
}

fn parse<'a>(bytes: &mut &'a [u8]) -> Option<(File<'a>, Table<'a>)> {
    *bytes = bytes.strip_prefix(b"GOL5")?;
    let current = number(bytes)? != 0;
    let whole = u64::from_le_bytes(bytes.split_off(..8)?.try_into().ok()?);
    let file = File { as_compiled: string(bytes)?, whole };
    if !current {
        return Some((file, Table::of_changed_rust()));
    }
    *bytes = bytes.strip_prefix(b"GOL5")?;
    bytes.split_off(..8)?;
    let krate = string(bytes)?;
    let go_file = string(bytes)?;
    let mut funcs = Vec::new();
    let mut takes_arguments = Vec::new();
    let mut items = Vec::new();
    for _ in 0..number(bytes)? {
        funcs.push(string(bytes)?);
        items.push(string(bytes)?);
        takes_arguments.push(bytes.split_off(..1)? != [0]);
    }
    let mut files = Vec::new();
    for _ in 0..number(bytes)? {
        files.push(string(bytes)?);
    }
    let mut runs = Vec::new();
    for _ in 0..number(bytes)? {
        let rust_line = number(bytes)?;
        let go_line = number(bytes)?;
        let fields = bytes.split_off(..8)?;
        let f = u16::from_le_bytes([fields[0], fields[1]]);
        if f != u16::MAX && f as usize >= funcs.len() {
            return None;
        }
        runs.push(Run {
            rust_line,
            rust_column: u16::from_le_bytes([fields[6], fields[7]]),
            go_line,
            func: (f != u16::MAX).then_some(f),
            file: u16::from_le_bytes([fields[2], fields[3]]),
            entry: fields[4] & 1 != 0,
        });
    }
    Some((
        file,
        Table {
            current,
            krate,
            go_file,
            funcs,
            takes_arguments,
            items,
            files,
            runs,
        },
    ))
}

pub fn tables(mut data: &[u8]) -> impl Iterator<Item = (File<'_>, Table<'_>)> {
    std::iter::from_fn(move || {
        let start = data.iter().position(|b| *b != 0)?;
        data = &data[start..];
        Some(parse(&mut data).expect("malformed Go source positions"))
    })
}
