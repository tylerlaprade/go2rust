use std::error::Error as Any;
use std::fmt::{self, Display};
use super::shared::{Shared, share};

#[derive(Clone, Default)]
pub struct Error(Option<Shared<dyn Any + Send + Sync>>);

#[derive(Debug)]
struct Made {
    text: String,
    wraps: Error,
}

impl Any for Made {
    fn source(&self) -> Option<&(dyn Any + 'static)> {
        self.wraps.0.as_deref().map(|e| e as _)
    }
}

impl Display for Made {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        self.text.fmt(f)
    }
}

impl Error {
    pub fn new(text: impl Display) -> Error {
        Error::wrapping(text, &Error(None))
    }

    pub fn wrapping(text: impl Display, wraps: &Error) -> Error {
        Error(Some(share(Made {
            text: text.to_string(),
            wraps: wraps.clone(),
        })))
    }

    pub fn of(value: impl Any + Send + Sync + 'static) -> Error {
        Error(Some(share(value)))
    }

    pub fn to<T: Any + Clone + 'static>(&self) -> Option<T> {
        self.0.as_deref().and_then(|e| (e as &(dyn Any + 'static)).downcast_ref()).cloned()
    }

    pub fn is_nil(&self) -> bool {
        self.0.is_none()
    }

    pub fn is(&self, target: &Error) -> bool {
        let address = |e: &(dyn Any + 'static)| (&raw const *e).cast::<()>();
        let target = target.0.as_deref().map(|e| address(e));
        let first = self.0.as_deref().map(|e| e as &(dyn Any + 'static));
        let mut next = first;
        while let Some(e) = next {
            if Some(address(e)) == target {
                return true;
            }
            next = e.source();
        }
        first.is_none() && target.is_none()
    }
}

impl Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match &self.0 {
            Some(e) => e.fmt(f),
            None => "<nil>".fmt(f),
        }
    }
}

impl fmt::Debug for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        Display::fmt(self, f)
    }
}
