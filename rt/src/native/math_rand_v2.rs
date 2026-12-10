//! math/rand/v2's runtime hook.

pub fn runtime_rand() -> u64 {
    super::rand64()
}
