//! math/rand's runtime hook.

pub fn runtime_rand() -> u64 {
    super::rand64()
}
