pub type Shared<T> = &'static T;

pub fn share<T>(value: T) -> Shared<T> {
    Box::leak(Box::new(value))
}
