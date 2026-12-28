use std::fmt;
use std::hash::{Hash, Hasher};
use std::ops::{Add, Deref};

#[derive(Clone)]
pub struct Str {
    bytes: *const [u8],
}

unsafe impl Send for Str {}
unsafe impl Sync for Str {}

impl Default for Str {
    fn default() -> Str {
        lit("")
    }
}

pub const fn lit(text: &'static str) -> Str {
    Str {
        bytes: text.as_bytes(),
    }
}

impl Str {
    pub fn slice(&self, lo: isize, hi: isize) -> Str {
        Str {
            bytes: &self[lo as usize..hi as usize],
        }
    }

    pub fn len(&self) -> isize {
        self.bytes.len() as isize
    }
}

impl From<Vec<u8>> for Str {
    fn from(made: Vec<u8>) -> Str {
        Str { bytes: made.leak() }
    }
}

impl From<String> for Str {
    fn from(made: String) -> Str {
        made.into_bytes().into()
    }
}

impl From<&'static str> for Str {
    fn from(text: &'static str) -> Str {
        lit(text)
    }
}

impl From<&String> for Str {
    fn from(made: &String) -> Str {
        made.clone().into()
    }
}

impl Deref for Str {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        unsafe { &*self.bytes }
    }
}

impl<T: AsRef<[u8]>> Add<T> for Str {
    type Output = Str;

    fn add(self, other: T) -> Str {
        [&self[..], other.as_ref()].concat().into()
    }
}

impl AsRef<[u8]> for Str {
    fn as_ref(&self) -> &[u8] {
        self
    }
}

impl PartialEq for Str {
    fn eq(&self, other: &Str) -> bool {
        self[..] == other[..]
    }
}

impl Eq for Str {}

impl PartialEq<&str> for Str {
    fn eq(&self, other: &&str) -> bool {
        self[..] == *other.as_bytes()
    }
}

impl PartialOrd for Str {
    fn partial_cmp(&self, other: &Str) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Str {
    fn cmp(&self, other: &Str) -> std::cmp::Ordering {
        self[..].cmp(&other[..])
    }
}

impl Hash for Str {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self[..].hash(state)
    }
}

impl fmt::Display for Str {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        String::from_utf8_lossy(self).fmt(f)
    }
}

impl fmt::Debug for Str {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        String::from_utf8_lossy(self).fmt(f)
    }
}
