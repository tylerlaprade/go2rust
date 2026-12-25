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

fn optimizes(level: &str, given: &str) -> bool {
    let mut asked = given.split('\u{1f}').filter_map(|g| match g {
        "-O" => Some("3"),
        _ => g.strip_prefix("-C").unwrap_or(g).strip_prefix("opt-level="),
    });
    asked.next_back().unwrap_or(level) != "0"
}

pub fn missing_here() -> Vec<&'static str> {
    let given = env::var("CARGO_ENCODED_RUSTFLAGS").unwrap_or_default();
    if optimizes(&env::var("OPT_LEVEL").unwrap_or_default(), &given) {
        missing(&given)
    } else {
        vec![]
    }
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

    #[test]
    fn compiler_flags_can_optimize_a_debug_build() {
        assert!(!optimizes("0", ""));
        assert!(!optimizes("3", "-C\u{1f}opt-level=0"));
        assert!(optimizes("0", "-Copt-level=3"));
        assert!(optimizes("0", "-O"));
        assert!(optimizes("s", "-Awarnings"));
    }
}
