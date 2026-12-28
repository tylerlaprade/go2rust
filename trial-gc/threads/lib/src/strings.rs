
use super::ptr::Ptr;
use super::string::Str;

pub fn index(s: &Str, part: impl AsRef<[u8]>) -> isize {
    let part = part.as_ref();
    (0..=s.len() - part.len() as isize)
        .find(|&i| s[i as usize..].starts_with(part))
        .unwrap_or(-1)
}

pub fn contains(s: &Str, part: impl AsRef<[u8]>) -> bool {
    index(s, part) >= 0
}

pub fn has_prefix(s: &Str, part: impl AsRef<[u8]>) -> bool {
    s.starts_with(part.as_ref())
}

pub fn has_suffix(s: &Str, part: impl AsRef<[u8]>) -> bool {
    s.ends_with(part.as_ref())
}

pub fn count(s: &Str, part: impl AsRef<[u8]>) -> isize {
    let part = part.as_ref();
    if part.is_empty() {
        characters(s).count() as isize + 1
    } else {
        split::<Vec<Str>>(s, part).len() as isize - 1
    }
}

pub fn split<L: From<Vec<Str>>>(s: &Str, separator: impl AsRef<[u8]>) -> L {
    let separator = separator.as_ref();
    if separator.is_empty() {
        return characters(s).collect::<Vec<Str>>().into();
    }
    let (mut parts, mut rest) = (vec![], s.clone());
    loop {
        let i = index(&rest, separator);
        if i < 0 {
            parts.push(rest);
            return parts.into();
        }
        parts.push(rest.slice(0, i));
        rest = rest.slice(i + separator.len() as isize, rest.len());
    }
}

pub fn join(parts: impl IntoIterator<Item: AsRef<[u8]>>, separator: impl AsRef<[u8]>) -> Str {
    let mut made = vec![];
    for (i, part) in parts.into_iter().enumerate() {
        if i > 0 {
            made.extend_from_slice(separator.as_ref());
        }
        made.extend_from_slice(part.as_ref());
    }
    made.into()
}

pub fn repeat(s: &Str, times: isize) -> Str {
    assert!(times >= 0, "strings: negative Repeat count");
    s[..].repeat(times as usize).into()
}

pub fn replace(s: &Str, old: impl AsRef<[u8]>, new: impl AsRef<[u8]>, most: isize) -> Str {
    let (old, new) = (old.as_ref(), new.as_ref());
    let (mut made, mut rest, mut done) = (vec![], s.clone(), 0);
    while done != most {
        let i = index(&rest, old);
        if i < 0 {
            break;
        }
        made.extend_from_slice(&rest[..i as usize]);
        made.extend_from_slice(new);
        rest = rest.slice(i + old.len() as isize, rest.len());
        done += 1;
    }
    made.extend_from_slice(&rest);
    made.into()
}

pub fn to_lower(s: &Str) -> Str {
    one_for_one(s, |c| c.to_lowercase())
}

pub fn to_upper(s: &Str) -> Str {
    one_for_one(s, |c| c.to_uppercase())
}

fn one_for_one<I: ExactSizeIterator<Item = char>>(s: &Str, change: impl Fn(char) -> I) -> Str {
    let text = String::from_utf8_lossy(s);
    let change = |c| Some(change(c)).filter(|to| to.len() == 1).and_then(|mut to| to.next()).unwrap_or(c);
    text.chars().map(change).collect::<String>().into()
}

fn characters(s: &Str) -> impl Iterator<Item = Str> {
    s.utf8_chunks()
        .flat_map(|chunk| {
            let good = chunk.valid().chars().map(|c| c.to_string().into_bytes());
            good.chain(chunk.invalid().iter().map(|b| vec![*b])).collect::<Vec<_>>()
        })
        .map(Str::from)
}

pub fn trim_space(s: &Str) -> Str {
    let end = String::from_utf8_lossy(s).trim_end().len() as isize;
    let kept = s.slice(0, end.min(s.len()));
    let start = kept.len() - String::from_utf8_lossy(&kept).trim_start().len() as isize;
    kept.slice(start, kept.len())
}

pub fn fields_func<L: From<Vec<Str>>>(s: &Str, separates: impl Fn(char) -> bool) -> L {
    let text = String::from_utf8_lossy(s);
    let parts = text.split(separates).filter(|part| !part.is_empty());
    parts.map(|part| part.to_string().into()).collect::<Vec<Str>>().into()
}

#[derive(Default)]
pub struct Builder(Vec<u8>);

impl Builder {
    pub fn push(&mut self, r: char) {
        self.push_str(r.encode_utf8(&mut [0; 4]).as_bytes());
    }

    pub fn push_str(&mut self, s: &[u8]) {
        self.0.extend_from_slice(s);
    }

    pub fn string(&self) -> Str {
        self.0.clone().into()
    }
}

impl std::fmt::Write for Builder {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        self.push_str(s.as_bytes());
        Ok(())
    }
}

impl Ptr<Builder> {
    pub fn string(&self) -> Str {
        unsafe { (*self.at()).string() }
    }
}

impl std::fmt::Write for Ptr<Builder> {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        unsafe { (*self.at()).write_str(s) }
    }
}
