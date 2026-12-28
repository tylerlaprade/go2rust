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

fn rewrites_paths(given: &str) -> bool {
    given.split('\u{1f}').any(|g| g.split('=').next() == Some("--remap-path-prefix"))
}

#[derive(Debug, PartialEq)]
pub enum Withheld {
    PathsRewritten,
    FlagsMissing(Vec<&'static str>),
}

fn withheld(level: &str, given: &str) -> Option<Withheld> {
    if rewrites_paths(given) {
        return Some(Withheld::PathsRewritten);
    }
    let missing = if optimizes(level, given) { missing(given) } else { vec![] };
    (!missing.is_empty()).then_some(Withheld::FlagsMissing(missing))
}

pub fn withheld_here() -> Option<Withheld> {
    withheld(&env::var("OPT_LEVEL").unwrap_or_default(), &env::var("CARGO_ENCODED_RUSTFLAGS").unwrap_or_default())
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
    fn rewritten_paths_withhold_lines_at_every_level() {
        let all = required().collect::<Vec<_>>().join("\u{1f}");
        for rewrite in ["--remap-path-prefix=/a=/b", "--remap-path-prefix\u{1f}/a=/b"] {
            for level in ["0", "3"] {
                assert_eq!(withheld(level, &format!("{all}\u{1f}{rewrite}")), Some(Withheld::PathsRewritten));
            }
        }
        for level in ["0", "3"] {
            assert_eq!(withheld(level, &format!("{all}\u{1f}--remap-path-scope=macro")), None);
        }
        assert_eq!(withheld("3", ""), Some(Withheld::FlagsMissing(required().collect())));
        assert_eq!(withheld("0", ""), None);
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
