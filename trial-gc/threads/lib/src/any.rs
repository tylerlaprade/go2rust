use std::any::Any as Whatever;
use super::shared::{Shared, share};

#[derive(Clone, Default)]
pub struct Any(Option<Shared<dyn Whatever + Send + Sync>>);

impl Any {
    pub fn new<T: Send + Sync + 'static>(value: T) -> Any {
        Any(Some(share(value)))
    }

    pub fn to<T: Clone + 'static>(&self) -> Option<T> {
        self.0.as_deref().and_then(|v| (v as &dyn Whatever).downcast_ref()).cloned()
    }
}
