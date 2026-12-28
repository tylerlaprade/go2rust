use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};

pub fn panic<T: Send + 'static>(value: T) -> ! {
    resume_unwind(Box::new(value))
}

pub fn recover<T: 'static, R>(f: impl FnOnce() -> R) -> Result<R, T> {
    catch_unwind(AssertUnwindSafe(f)).map_err(|value| match value.downcast::<T>() {
        Ok(value) => *value,
        Err(other) => resume_unwind(other),
    })
}
