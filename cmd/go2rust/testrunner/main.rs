//! Runs this module's Go tests, as `go test` does.
//!
//!     cargo test                              every package
//!     cargo test -- ./store -run Name -v      one package, with go test's flags

mod packages;

use packages::PACKAGES;
use std::collections::{HashMap, HashSet};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::path::{Component, Path, PathBuf};
use std::process::{exit, Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{mpsc, Mutex};
use std::time::Instant;

pub struct Package {
    path: &'static str,
    folder: &'static str,
    tests: Tests,
}

#[allow(dead_code)]
enum Tests {
    None,
    Program(&'static str),
    NotTranslated(&'static str),
}

struct Asked {
    patterns: Vec<String>,
    for_tests: Vec<String>,
    at_once: usize,
    shows_passing: bool,
    benchmarks: bool,
    stops_at_failure: bool,
}

/// Where `go test` is in its command line: it takes packages from one place
/// in it, before any flag it doesn't know, and an argument right after such
/// a flag may be the flag's value.
enum Naming {
    NotYet,
    Now,
    PerhapsAValue,
    Done,
}

struct Run {
    output: Vec<u8>,
    passed: bool,
    missed: Vec<String>,
}

impl Run {
    fn without_a_program(output: String, passed: bool) -> Run {
        Run { output: output.into_bytes(), passed, missed: Vec::new() }
    }
}

const SWITCHES: &[&str] = &["artifacts", "benchmem", "failfast", "fullpath", "short", "v"];
const SETTINGS: &[&str] = &[
    "bench", "benchtime", "blockprofile", "blockprofilerate", "count", "cpu", "cpuprofile", "list", "memprofile", "memprofilerate",
    "mutexprofile", "mutexprofilefraction", "outputdir", "parallel", "run", "shuffle", "skip", "timeout", "trace",
];
const NOT_HERE: &[&str] = &[
    "asan", "c", "cover", "covermode", "coverpkg", "coverprofile", "exec", "fuzz", "fuzzminimizetime", "fuzztime", "json", "msan", "o",
    "race", "tags", "vet",
];

fn main() {
    let asked = Asked::from(std::env::args().skip(1).collect());
    let here = std::env::current_dir().unwrap_or_else(|e| stop(&format!("the current folder: {e}")));
    let Some(root) = here.ancestors().nth(2) else { stop("run the tests with cargo test") };
    let chosen = asked.packages();
    let mut all_found = true;
    for pattern in asked.patterns.iter().filter(|pattern| !PACKAGES.iter().any(|p| p.is_named_by(pattern))) {
        if pattern.contains("...") && !pattern.starts_with('.') {
            eprintln!("go tests: warning: {pattern} matched no packages");
        } else {
            all_found = false;
            eprintln!("# {pattern}\ngo tests: go2rust translated no package of this name");
            println!("FAIL\t{pattern} [setup failed]");
        }
    }
    if chosen.is_empty() && all_found {
        eprintln!("no packages to test");
        exit(1);
    }
    for package in &chosen {
        if let Tests::NotTranslated(why) = package.tests {
            eprintln!("# {}\n{why}", package.path);
        }
    }
    let programs = build(root, &chosen);
    let passed = run_all(root, &asked, &chosen, &programs);
    if !passed || !all_found {
        println!("FAIL");
        exit(1);
    }
}

fn stop(why: &str) -> ! {
    eprintln!("go tests: {why}");
    exit(2)
}

impl Asked {
    fn from(args: Vec<String>) -> Asked {
        let mut asked = Asked {
            patterns: Vec::new(),
            for_tests: vec!["-test.paniconexit0".into()],
            at_once: std::thread::available_parallelism().map_or(1, usize::from),
            shows_passing: false,
            benchmarks: false,
            stops_at_failure: false,
        };
        let mut timeout = "10m0s".to_string();
        let mut args = args.into_iter();
        let mut naming = Naming::NotYet;
        while let Some(arg) = args.next() {
            if arg == "--" {
                asked.for_tests.push(arg);
                asked.for_tests.extend(args);
                break;
            }
            let flag = arg.strip_prefix("--").or_else(|| arg.strip_prefix('-')).filter(|flag| !flag.is_empty() && !flag.starts_with(['-', '=']));
            let Some(flag) = flag else {
                match naming {
                    Naming::NotYet | Naming::Now => {
                        naming = Naming::Now;
                        asked.patterns.push(arg);
                    }
                    Naming::PerhapsAValue => {
                        naming = Naming::Done;
                        asked.for_tests.push(arg);
                    }
                    Naming::Done => {
                        asked.for_tests.push(arg);
                        asked.for_tests.extend(args);
                        break;
                    }
                }
                continue;
            };
            if matches!(naming, Naming::Now | Naming::PerhapsAValue) {
                naming = Naming::Done;
            }
            if flag == "args" {
                asked.for_tests.extend(args);
                break;
            }
            let (name, value) = flag.split_once('=').map_or((flag, None), |(name, value)| (name, Some(value.to_string())));
            let name = name.strip_prefix("test.").unwrap_or(name);
            if NOT_HERE.contains(&name) {
                stop(&format!("-{name} works only with go test, on the Go source"));
            }
            if SWITCHES.contains(&name) {
                let value = value.unwrap_or_else(|| "true".into());
                let on = !matches!(value.as_str(), "false" | "0" | "f" | "F" | "FALSE" | "False");
                asked.shows_passing |= name == "v" && on;
                asked.stops_at_failure |= name == "failfast" && on;
                asked.for_tests.push(format!("-test.{name}={value}"));
                continue;
            }
            if name != "p" && !SETTINGS.contains(&name) {
                naming = if value.is_some() { Naming::Done } else { Naming::PerhapsAValue };
                asked.for_tests.push(arg);
                continue;
            }
            let value = value.or_else(|| args.next()).unwrap_or_else(|| stop(&format!("-{name} needs a value")));
            match name {
                "p" => asked.at_once = value.parse().ok().filter(|n| *n > 0).unwrap_or_else(|| stop("-p needs a number above 0")),
                "timeout" => timeout = value,
                _ => {
                    asked.shows_passing |= name == "list";
                    asked.benchmarks |= name == "bench";
                    asked.for_tests.push(format!("-test.{name}={value}"));
                }
            }
        }
        asked.for_tests.insert(1, format!("-test.timeout={timeout}"));
        asked
    }

    fn packages(&self) -> Vec<&'static Package> {
        if self.patterns.is_empty() {
            return PACKAGES.iter().collect();
        }
        let mut chosen: Vec<&Package> = Vec::new();
        for pattern in &self.patterns {
            for package in PACKAGES.iter().filter(|p| p.is_named_by(pattern)) {
                if !chosen.iter().any(|c| c.path == package.path) {
                    chosen.push(package);
                }
            }
        }
        chosen
    }
}

impl Package {
    fn is_named_by(&self, pattern: &str) -> bool {
        let pattern = pattern.replace('\\', "/");
        let (path, pattern) = match pattern.strip_prefix("./") {
            Some(folder) => (self.folder, folder),
            None if pattern == "." => (self.folder, ""),
            None => (self.path, pattern.as_str()),
        };
        match pattern.trim_end_matches('/').strip_suffix("...") {
            Some(above) => path == above.trim_end_matches('/') || path.starts_with(above),
            None => path == pattern.trim_end_matches('/'),
        }
    }
}

fn build(root: &Path, chosen: &[&Package]) -> HashMap<String, PathBuf> {
    let mut cargo = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
    cargo.current_dir(root).args(["build", "--keep-going", "--message-format=json-render-diagnostics"]);
    if !cfg!(debug_assertions) {
        cargo.arg("--release");
    }
    if let Some(path) = path_without_cargos_folders() {
        cargo.env("PATH", path);
    }
    let mut programs = 0;
    for package in chosen {
        if let Tests::Program(name) = package.tests {
            cargo.args(["-p", name]);
            programs += 1;
        }
    }
    let mut built = HashMap::new();
    if programs == 0 {
        return built;
    }
    let mut building = cargo.stdout(Stdio::piped()).spawn().unwrap_or_else(|e| stop(&format!("cargo build: {e}")));
    for line in BufReader::new(building.stdout.take().expect("a pipe")).lines().map_while(Result::ok) {
        if let Some(program) = executable(&line).map(PathBuf::from) {
            let name = program.file_stem().unwrap_or_default().to_string_lossy().into_owned();
            built.insert(name, program);
        }
    }
    if let Err(e) = building.wait() {
        stop(&format!("cargo build: {e}"));
    }
    built
}

fn path_without_cargos_folders() -> Option<std::ffi::OsString> {
    if !cfg!(windows) {
        return None;
    }
    let folders: Vec<PathBuf> = std::env::split_paths(&std::env::var_os("PATH")?).collect();
    let last_added = folders.iter().position(|f| f.ends_with("lib") && f.ancestors().nth(2).is_some_and(|f| f.ends_with("rustlib")))?;
    std::env::join_paths(&folders[last_added + 1..]).ok()
}

fn executable(message: &str) -> Option<String> {
    let (_, rest) = message.split_once("\"executable\":\"")?;
    let mut path = String::new();
    let mut letters = rest.chars();
    loop {
        match letters.next()? {
            '"' => return Some(path),
            '\\' => match letters.next()? {
                'u' => {
                    let code: String = letters.by_ref().take(4).collect();
                    path.push(char::from_u32(u32::from_str_radix(&code, 16).ok()?)?);
                }
                escaped => path.push(escaped),
            },
            letter => path.push(letter),
        }
    }
}

fn run_all(root: &Path, asked: &Asked, chosen: &[&Package], programs: &HashMap<String, PathBuf>) -> bool {
    let next = AtomicUsize::new(0);
    let failed = AtomicBool::new(false);
    let missed = Mutex::new(Vec::new());
    let at_once = if asked.benchmarks { 1 } else { asked.at_once.min(chosen.len()).max(1) };
    let live = asked.benchmarks || asked.shows_passing && at_once == 1;
    let (reports, finished): (Vec<_>, Vec<_>) = chosen.iter().map(|_| mpsc::channel::<Vec<u8>>()).unzip();
    let reports = Mutex::new(reports.into_iter().map(Some).collect::<Vec<_>>());
    std::thread::scope(|scope| {
        for _ in 0..at_once {
            scope.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                let Some(package) = chosen.get(i) else { break };
                let report = reports.lock().unwrap_or_else(|e| e.into_inner())[i].take();
                if asked.stops_at_failure && failed.load(Ordering::Relaxed) {
                    continue;
                }
                let run = run(root, asked, package, programs, live);
                if !run.passed {
                    failed.store(true, Ordering::Relaxed);
                }
                if !run.missed.is_empty() {
                    missed.lock().unwrap_or_else(|e| e.into_inner()).push((i, run.missed));
                }
                if let Some(report) = report {
                    let _ = report.send(run.output);
                }
            });
        }
        for output in finished {
            if let Ok(output) = output.recv() {
                show(&output);
            }
        }
    });
    let mut missed = missed.into_inner().unwrap_or_else(|e| e.into_inner());
    missed.sort();
    for (i, names) in missed {
        eprintln!("go tests: {} looked for files that go2rust does not copy, so what it checks can differ from go test: {}", chosen[i].path, names.join(", "));
    }
    !failed.into_inner()
}

fn show(output: &[u8]) {
    let mut out = io::stdout().lock();
    let _ = out.write_all(output).and_then(|()| out.flush());
}

fn run(root: &Path, asked: &Asked, package: &Package, programs: &HashMap<String, PathBuf>, live: bool) -> Run {
    let path = package.path;
    let program = match package.tests {
        Tests::None => return Run::without_a_program(format!("?   \t{path}\t[no test files]\n"), true),
        Tests::NotTranslated(_) => None,
        Tests::Program(name) => programs.get(name),
    };
    let Some(program) = program else { return Run::without_a_program(format!("FAIL\t{path} [build failed]\n"), false) };
    let folder = package.folder.split('/').filter(|part| !part.is_empty()).fold(root.to_path_buf(), |folder, part| folder.join(part));
    let start = Instant::now();
    let (status, mut output) = match outcome(program, &folder, asked, live) {
        Ok(outcome) => outcome,
        Err(e) => return Run::without_a_program(format!("{}: {e}\nFAIL\t{path}\t0.000s\n", program.display()), false),
    };
    let took = start.elapsed().as_secs_f64();
    let nothing_ran = [b"\n".as_slice(), &output].concat().windows(NOTHING_RAN.len()).any(|text| text == NOTHING_RAN);
    let passed = status.success();
    let printed = !output.is_empty();
    let unfinished_line = output.last().is_some_and(|last| *last != b'\n');
    if live || passed && !asked.shows_passing {
        output.clear();
    }
    if !passed && (!printed || status.code().is_none()) {
        output.extend_from_slice(format!("{}\n", how_it_ended(status)).as_bytes());
    } else if unfinished_line && (live || !output.is_empty()) {
        output.push(b'\n');
    }
    let verdict = match (passed, nothing_ran) {
        (true, true) => format!("ok  \t{path}\t{took:.3}s [no tests to run]\n"),
        (true, false) => format!("ok  \t{path}\t{took:.3}s\n"),
        (false, _) => format!("FAIL\t{path}\t{took:.3}s\n"),
    };
    output.extend_from_slice(verdict.as_bytes());
    Run { output, passed, missed: looked_for_and_left_out(root, &folder, &opened(program)) }
}

const NOTHING_RAN: &[u8] = b"\ntesting: warning: no tests to run\n";

fn outcome(program: &Path, folder: &Path, asked: &Asked, live: bool) -> io::Result<(ExitStatus, Vec<u8>)> {
    let (mut reader, writer) = io::pipe()?;
    let mut command = Command::new(program);
    let mut log = std::ffi::OsString::from("-test.testlogfile=");
    log.push(opened(program));
    let _ = std::fs::remove_file(opened(program));
    command.arg(log).args(&asked.for_tests).current_dir(folder).env("PWD", folder).stdin(Stdio::null()).stdout(writer.try_clone()?).stderr(writer);
    let mut running = command.spawn()?;
    drop(command);
    let mut output = Vec::new();
    let mut some = [0; 8192];
    loop {
        let n = reader.read(&mut some)?;
        if n == 0 {
            break;
        }
        output.extend_from_slice(&some[..n]);
        if live {
            show(&some[..n]);
        }
    }
    Ok((running.wait()?, output))
}

fn opened(program: &Path) -> PathBuf {
    program.with_extension("opened.txt")
}

fn looked_for_and_left_out(root: &Path, folder: &Path, log: &Path) -> Vec<String> {
    let left_out: HashSet<&str> = include_str!("left_out.txt").lines().collect();
    let mut here = folder.to_path_buf();
    let mut missed = Vec::new();
    let log = std::fs::read_to_string(log).unwrap_or_default();
    let mut lines = log.lines().filter(|line| !line.starts_with("getenv ")).peekable();
    while let Some(line) = lines.next() {
        let Some((what, name)) = line.split_once(' ') else { continue };
        let path = plain(&here.join(name));
        let below = || Some(path.strip_prefix(root).ok()?.iter().map(|part| part.to_string_lossy()).collect::<Vec<_>>().join("/"));
        let kinds: &[&str] = match what {
            "chdir" => {
                here = path;
                continue;
            }
            "open" if name == "." && lines.peek().is_some_and(|next| next.starts_with("chdir ")) => continue,
            "open" => &["file", "folder"],
            "stat" => &["file"],
            _ => continue,
        };
        let Some(name) = below() else { continue };
        let name = if name.is_empty() { ".".to_string() } else { name };
        if kinds.iter().any(|kind| left_out.contains(hash(&format!("{kind} {name}")).as_str())) && !missed.contains(&name) {
            missed.push(name);
        }
    }
    missed
}

fn plain(path: &Path) -> PathBuf {
    let mut plain = PathBuf::new();
    for part in path.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => {
                plain.pop();
            }
            Component::Prefix(_) | Component::RootDir | Component::Normal(_) => plain.push(part),
        }
    }
    plain
}

fn hash(text: &str) -> String {
    format!("{:016x}", text.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3)))
}

fn how_it_ended(status: ExitStatus) -> String {
    match status.code() {
        Some(code) => format!("exit status {code}"),
        None => status.to_string(),
    }
}
