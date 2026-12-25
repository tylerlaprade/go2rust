use super::Result;
use std::env;

const CONFIG: &str = include_str!("cargo-config.toml");

fn required() -> impl Iterator<Item = &'static str> {
    CONFIG.split('"').skip(1).step_by(2)
}

fn missing(given: &str) -> Vec<&'static str> {
    required()
        .filter(|flag| {
            let value = flag.strip_prefix("-C").unwrap_or(flag);
            !given.split('\u{1f}').any(|g| g == *flag || g == value)
        })
        .collect()
}

pub fn check() -> Result<()> {
    if env::args_os().len() > 1 || env::var("OPT_LEVEL").as_deref() == Ok("0") {
        return Ok(());
    }
    let missing = missing(&env::var("CARGO_ENCODED_RUSTFLAGS").unwrap_or_default());
    if missing.is_empty() {
        return Ok(());
    }
    Err(format!(
        "an optimized build needs these compiler flags, or calls that look alike report each other's Go lines:\n    {}\nRun cargo in the program's folder, whose .cargo/config.toml sets them. RUSTFLAGS and your own Cargo configuration can replace them; add them there too.",
        missing.join(" ")
    )
    .into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_flag_is_required() {
        let all: Vec<_> = required().collect();
        assert_eq!(all.len(), 6);
        assert!(all.iter().all(|f| f.starts_with("-Cllvm-args=-")));
        assert!(missing(&all.join("\u{1f}")).is_empty());
        for left_out in &all {
            let rest: Vec<_> = all.iter().copied().filter(|f| f != left_out).collect();
            assert_eq!(missing(&rest.join("\u{1f}")), [*left_out]);
        }
        let apart = all.join("\u{1f}").replace("-Cllvm", "-C\u{1f}llvm");
        assert!(missing(&apart).is_empty());
        assert_eq!(missing("-Awarnings"), all);
    }
}
