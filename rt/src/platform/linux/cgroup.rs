use std::fs::File;
use std::io::{BufRead, BufReader};
use std::os::unix::ffi::OsStringExt;
use std::os::unix::fs::FileExt;
use std::path::PathBuf;

const LONGEST_PATH: usize = 4096;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Version {
    V1,
    V2,
}

pub(super) enum Limit {
    QuotaAndPeriod(File, File),
    Max(File),
}

impl Limit {
    pub(super) fn of_this_process() -> Option<Limit> {
        let (cgroup, version) = cgroup_with_processors(BufReader::new(File::open("/proc/self/cgroup").ok()?))?;
        let folder = folder_of(&cgroup, version, BufReader::new(File::open("/proc/self/mountinfo").ok()?))?;
        let open = |name: &str| {
            let path = [&folder, name.as_bytes()].concat();
            File::open(PathBuf::from(std::ffi::OsString::from_vec(path))).ok()
        };
        Some(match version {
            Version::V1 => Limit::QuotaAndPeriod(open("/cpu.cfs_quota_us")?, open("/cpu.cfs_period_us")?),
            Version::V2 => Limit::Max(open("/cpu.max")?),
        })
    }

    pub(super) fn processors(&self) -> Option<f64> {
        match self {
            Limit::QuotaAndPeriod(quota, period) => {
                let quota = microseconds(&now_in(quota)?)?;
                if quota < 0 { None } else { Some(quota as f64 / microseconds(&now_in(period)?)? as f64) }
            }
            Limit::Max(max) => processors_of_max(&now_in(max)?),
        }
    }
}

fn now_in(file: &File) -> Option<Vec<u8>> {
    let mut text = [0u8; 64];
    let n = file.read_at(&mut text, 0).ok()?;
    if n == text.len() { None } else { Some(text[..n].to_vec()) }
}

fn number(text: &[u8]) -> Option<i64> {
    std::str::from_utf8(text).ok()?.parse().ok()
}

fn until(end: u8, text: &[u8]) -> Option<(&[u8], &[u8])> {
    let at = text.iter().position(|b| *b == end)?;
    Some((&text[..at], &text[at + 1..]))
}

fn microseconds(text: &[u8]) -> Option<i64> {
    number(until(b'\n', text)?.0)
}

fn processors_of_max(text: &[u8]) -> Option<f64> {
    let (quota, period) = until(b' ', text)?;
    if quota == b"max" {
        return None;
    }
    Some(number(quota)? as f64 / microseconds(period)? as f64)
}

fn has_cpu(controllers: &[u8]) -> bool {
    controllers.split(|b| *b == b',').any(|controller| controller == b"cpu")
}

fn next_line(lines: &mut impl BufRead) -> Option<Vec<u8>> {
    let mut line = Vec::new();
    match lines.read_until(b'\n', &mut line) {
        Ok(n) if n > 0 => Some(line),
        _ => None,
    }
}

fn cgroup_with_processors(mut lines: impl BufRead) -> Option<(Vec<u8>, Version)> {
    let mut found = None;
    while let Some(line) = next_line(&mut lines) {
        let (hierarchy, rest) = until(b':', line.strip_suffix(b"\n")?)?;
        let (controllers, path) = until(b':', rest)?;
        if !path.starts_with(b"/") || path.len() > LONGEST_PATH {
            return None;
        }
        if hierarchy == b"0" {
            found = Some((path.to_vec(), Version::V2));
        } else if has_cpu(controllers) {
            return Some((path.to_vec(), Version::V1));
        }
    }
    found
}

fn folder_of(cgroup: &[u8], version: Version, mut lines: impl BufRead) -> Option<Vec<u8>> {
    while let Some(line) = next_line(&mut lines) {
        let mut rest = line.strip_suffix(b"\n").unwrap_or(&line);
        for _ in 0..3 {
            rest = until(b' ', rest)?.1;
        }
        let (root, rest) = until(b' ', rest)?;
        if !root.starts_with(b"/") {
            return None;
        }
        let (mount, mut rest) = until(b' ', rest)?;
        loop {
            let at = rest.iter().position(|b| *b == b' ')?;
            if at + 3 >= rest.len() {
                return None;
            }
            let ends_the_optional_fields = &rest[at..at + 3] == b" - ";
            rest = &rest[at + if ends_the_optional_fields { 3 } else { 1 }..];
            if ends_the_optional_fields {
                break;
            }
        }
        let (kind, rest) = until(b' ', rest)?;
        match version {
            Version::V1 if kind != b"cgroup" || !has_cpu(until(b' ', rest)?.1) => continue,
            Version::V2 if kind != b"cgroup2" => continue,
            Version::V1 | Version::V2 => {}
        }
        let root = unescaped(root)?;
        if !is_within(cgroup, &root) {
            continue;
        }
        let below = if root.len() == 1 && cgroup.len() > 1 { cgroup } else { &cgroup[root.len()..] };
        if is_within(below, b"/..") {
            continue;
        }
        let folder = [&unescaped(mount)?, below].concat();
        return (folder.len() <= LONGEST_PATH).then_some(folder);
    }
    None
}

fn is_within(path: &[u8], folder: &[u8]) -> bool {
    folder.len() == 1 || path.strip_prefix(folder).is_some_and(|rest| rest.is_empty() || rest[0] == b'/')
}

fn unescaped(text: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(text.len());
    let mut rest = text;
    while let Some((&b, after)) = rest.split_first() {
        rest = if b == b'\\' {
            let (digits, after) = after.split_at_checked(3)?;
            let value = digits.iter().try_fold(0u32, |value, d| (b'0'..=b'7').contains(d).then(|| value * 8 + u32::from(d - b'0')))?;
            out.push(u8::try_from(value).ok()?);
            after
        } else {
            out.push(b);
            after
        };
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(cgroups: &str, mounts: &str) -> Option<String> {
        let (cgroup, version) = cgroup_with_processors(cgroups.as_bytes())?;
        folder_of(&cgroup, version, mounts.as_bytes()).map(|folder| String::from_utf8(folder).unwrap())
    }

    #[test]
    fn a_limit_is_read_as_go_reads_it() {
        assert_eq!(processors_of_max(b"250000 100000\n"), Some(2.5));
        assert_eq!(processors_of_max(b"max 100000\n"), None);
        assert_eq!(processors_of_max(b"500000 100000"), None);
        assert_eq!(processors_of_max(b"500000us 100000\n"), None);
        assert_eq!(processors_of_max(b"500000\n"), None);
        assert_eq!(microseconds(b"-1\n"), Some(-1));
        assert_eq!(microseconds(b"500000"), None);
        assert_eq!(microseconds(b"1000 5000\n"), None);
    }

    #[test]
    fn the_folder_with_the_limit_is_the_one_go_finds() {
        let v1 = "22 1 8:1 / / rw - ext4 /dev/root rw\n49 22 0:37 / /sys/fs/cgroup/memory rw - cgroup cgroup rw,memory\n54 22 0:38 / /sys/fs/cgroup/cpu rw shared:7 - cgroup cgroup rw,cpu,cpuacct\n";
        let v2 = "22 1 8:1 / / rw - ext4 /dev/root rw\n25 21 0:22 / /sys/fs/cgroup rw - cgroup2 cgroup2 rw\n";
        assert_eq!(folder("2:cpu,cpuacct:/a/b\n1:memory:/m\n0::/c\n", v1).as_deref(), Some("/sys/fs/cgroup/cpu/a/b"));
        assert_eq!(folder("0::/a/b/c\n", v2).as_deref(), Some("/sys/fs/cgroup/a/b/c"));
        assert_eq!(folder("0::/\n", v2).as_deref(), Some("/sys/fs/cgroup"));
        assert_eq!(folder("0::/box/in\n", "1 2 0:3 /box /m\\040n rw - cgroup2 none rw\n").as_deref(), Some("/m n/in"));
        assert_eq!(folder("0::/boxes\n", "1 2 0:3 /box /mnt rw - cgroup2 none rw\n"), None);
        assert_eq!(folder("0::/../in\n", v2), None);
        assert_eq!(folder("0::/../in\n", "1 2 0:3 /../in /mnt rw - cgroup2 none rw\n").as_deref(), Some("/mnt"));
        assert_eq!(folder("0::/a", v2), None);
        assert_eq!(folder("1:memory:/m\n", v1), None);
        assert_eq!(folder("0::/\n", "1 2 0:3 / /\\1 rw - cgroup2 none rw\n"), None);
    }
}
